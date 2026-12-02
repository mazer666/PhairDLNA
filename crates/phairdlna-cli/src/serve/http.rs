//! The HTTP server of the daemon.
//!
//! What: the routes the daemon serves — the device description, the two
//!       service descriptions, the two control endpoints, the media and the
//!       artwork.
//! Why: the daemon is what a client talks to. The routes are the contract of
//!       the specification (`F-02`, `F-03`, `F-04`, `F-06`), and every one of
//!       them is answered by the core, so that the rules live in one place and
//!       not in the socket code (`INT-090`).
//! Example: `GET /description.xml` answers the document a client reads to learn
//!       what the server is.

use std::net::IpAddr;
use std::sync::Arc;

use axum::body::Body;
use axum::extract::{ConnectInfo, DefaultBodyLimit, Extension, State};
use axum::http::{HeaderMap as AxumHeaders, HeaderValue, StatusCode};
use axum::response::Response;
use axum::routing::{any, get, post};
use axum::Router;
use phairdlna_core::profile::ProfileStore;
use phairdlna_core::scheduler::Priority;
use phairdlna_core::security::TrustedClients;
use phairdlna_core::upnp::DeviceDescription;
use phairdlna_core::upnp::Dispatcher;
use phairdlna_core::upnp::ServiceSpec;
use tower_http::timeout::TimeoutLayer;

use super::artwork_route::artwork;
use super::guard::{self, Guard};
use super::library::Library;
use super::limit::PeerAddress;
use super::log::Logger;
use super::media::MediaLibrary;
use super::media_route::media;
use super::pictures::Pictures;
use super::resources::Resources;
use super::source_offer::source_offer;
use super::transfers::Transfers;

/// What the handlers of the daemon share.
pub struct ServerContext {
    /// The library of the daemon: the catalogue and the rules that keep it fresh.
    pub library: Library,
    /// The media of the library, and the roots they may not leave.
    pub media: MediaLibrary,
    /// The pictures the daemon produced and keeps.
    pub pictures: Pictures,
    /// The description of the device, with the base URL of this server.
    pub description: DeviceDescription,
    /// The base URL the documents are built with.
    pub base_url: String,
    /// Where the daemon writes what it has to say.
    pub logger: Logger,
    /// The rules every request must pass.
    pub guard: Arc<Guard>,
    /// The transfers that are running.
    pub transfers: Transfers,
    /// The scheduler of the work of the daemon.
    pub resources: Resources,
    /// Client compatibility profile registry (F-07, INT-100..INT-104).
    pub profiles: ProfileStore,
    /// User-selected external transcoder settings, kept for media delivery.
    pub transcode: phairdlna_core::config::TranscodeSection,
    /// The clients that may make the server start a transcoder (`S-01`).
    pub trusted: TrustedClients,
    /// Per-daemon transcode process concurrency slots.
    pub transcode_slots: Arc<tokio::sync::Semaphore>,
    /// Client IPs recently seen with a TV profile requiring lossless-audio remuxing.
    pub remux_clients: Arc<std::sync::RwLock<std::collections::HashSet<IpAddr>>>,
}

impl ServerContext {
    /// Whether the client at the address may make the server start a process.
    ///
    /// The list of the trusted clients is the rule. An empty list keeps the
    /// behaviour of the local network, and a list that names clients lets
    /// only those clients start a transcoder (`S-01`).
    pub fn trusts(&self, address: Option<IpAddr>) -> bool {
        self.trusted.admits(address.as_ref())
    }

    /// Remembers whether a client IP identified itself as a remux-needing TV.
    pub fn set_remux_client(&self, ip: IpAddr, remux: bool) {
        if let Ok(mut clients) = self.remux_clients.write() {
            if remux {
                clients.insert(ip);
            } else {
                clients.remove(&ip);
            }
        }
    }

    /// Whether a client IP was previously seen with a remux-needing TV profile.
    pub fn is_remux_client(&self, ip: IpAddr) -> bool {
        self.remux_clients
            .read()
            .is_ok_and(|clients| clients.contains(&ip))
    }
}

/// The address of the client that sent the request.
///
/// The address comes from the socket and not from a header: a header is
/// written by the client, and a client that is not trusted may write whatever
/// it likes (`CFG-009`). A request that arrives without an address is a
/// request whose sender the server cannot name, and such a request is never
/// trusted with a transcoder (`S-01`).
pub(super) fn peer_address(
    connect: Option<&Extension<ConnectInfo<PeerAddress>>>,
) -> Option<IpAddr> {
    connect.map(|info| info.0 .0 .0.ip())
}

/// The content type of an XML answer.
const XML: &str = "text/xml; charset=\"utf-8\"";

/// Builds the routes of the daemon.
///
/// The service documents and the control endpoints are served at the paths the
/// device description advertises, so that a client that follows the
/// description finds them (`INT-021`, `INT-022`). The paths other servers use
/// are served as well, because a client may hard-code them.
///
/// **The rules come first.** The guard reads the request before a handler
/// sees it, and the body of a request is bounded before it is read: a request
/// that names another host, or that is too large, never reaches the library
/// (`SEC-011`, `SEC-071`).
pub fn router(context: Arc<ServerContext>) -> Router {
    let content = ServiceSpec::content_directory();
    let manager = ServiceSpec::connection_manager();
    let limits = context.guard.limits();
    Router::new()
        .route("/description.xml", get(description))
        .route("/icon-120.png", get(device_icon))
        .route(content.definition().scpd_path, get(content_directory_scpd))
        .route(manager.definition().scpd_path, get(connection_manager_scpd))
        .route(
            content.definition().control_path,
            post(content_directory_control),
        )
        .route(
            manager.definition().control_path,
            post(connection_manager_control),
        )
        .route("/ContentDirectory/scpd.xml", get(content_directory_scpd))
        .route("/ConnectionManager/scpd.xml", get(connection_manager_scpd))
        .route("/ContentDirectory/control", post(content_directory_control))
        .route(
            "/ConnectionManager/control",
            post(connection_manager_control),
        )
        .route(content.definition().event_path, any(event_subscription))
        .route(manager.definition().event_path, any(event_subscription))
        .route("/media/{id}", get(media).head(media))
        .route("/art/{id}", get(artwork))
        .route("/source", get(source_offer).head(source_offer))
        .layer(DefaultBodyLimit::max(limits.body_bytes))
        .layer(TimeoutLayer::with_status_code(
            StatusCode::REQUEST_TIMEOUT,
            limits.read_timeout,
        ))
        .layer(axum::middleware::from_fn_with_state(
            Arc::clone(&context.guard),
            guard::enforce,
        ))
        .with_state(context)
}

/// Answers the description of the device.
async fn description(State(context): State<Arc<ServerContext>>) -> Response {
    xml_response(context.description.to_xml())
}

/// Answers the PNG icon advertised by the device description.
async fn device_icon() -> Response {
    let mut response = Response::new(Body::from(
        include_bytes!("../../../phairdlna-core/src/upnp/icon-120.png").as_slice(),
    ));
    response.headers_mut().insert(
        axum::http::header::CONTENT_TYPE,
        HeaderValue::from_static("image/png"),
    );
    response
}

/// Answers the description of the ContentDirectory service.
async fn content_directory_scpd() -> Response {
    xml_response(ServiceSpec::content_directory().to_xml())
}

/// Answers the description of the ConnectionManager service.
async fn connection_manager_scpd() -> Response {
    xml_response(ServiceSpec::connection_manager().to_xml())
}

/// Answers a control request of the ContentDirectory service.
async fn content_directory_control(
    State(context): State<Arc<ServerContext>>,
    connect: Option<Extension<ConnectInfo<PeerAddress>>>,
    headers: AxumHeaders,
    body: String,
) -> Response {
    control_response(
        &context,
        &headers,
        &body,
        ServiceSpec::content_directory(),
        peer_address(connect.as_ref()),
    )
    .await
}

/// Answers a control request of the ConnectionManager service.
async fn connection_manager_control(
    State(context): State<Arc<ServerContext>>,
    connect: Option<Extension<ConnectInfo<PeerAddress>>>,
    headers: AxumHeaders,
    body: String,
) -> Response {
    control_response(
        &context,
        &headers,
        &body,
        ServiceSpec::connection_manager(),
        peer_address(connect.as_ref()),
    )
    .await
}

/// Answers a control request with the SOAP dispatcher of the core.
///
/// The path decides which service the client thinks it is talking to. A
/// request for another service is refused here, so that a service never
/// answers on the address of another one.
async fn control_response(
    context: &ServerContext,
    headers: &AxumHeaders,
    body: &str,
    service: ServiceSpec,
    address: Option<IpAddr>,
) -> Response {
    let action = headers
        .get("SOAPACTION")
        .and_then(|value| value.to_str().ok())
        .map(|value| value.trim_matches('"'));
    if !request_belongs_to(body, &service) {
        context.logger.warn(
            "a control request was sent to the wrong service",
            &[("service", service.definition().service_type)],
        );
        return fault_response();
    }
    // The work of the control plane runs in the control plane class of the
    // scheduler, so that the answer of a client comes before the work of the
    // library (`RES-001`).
    let user_agent = headers
        .get(axum::http::header::USER_AGENT)
        .and_then(|v| v.to_str().ok());
    let profile_name = context
        .profiles
        .match_client(user_agent)
        .map_or("plain", |profile| profile.id.as_str());
    context.logger.info(
        "protocol profile selected for control response",
        &[("profile", profile_name)],
    );
    let policy = protocol_policy(context, user_agent, address);
    let library = context.library.clone();
    let base_url = context.base_url.clone();
    let request_body = body.to_owned();
    let action = action.map(|value| value.to_owned());
    let answer = match context
        .resources
        .run(Priority::ControlPlane, move || {
            library.with_catalogue(|catalogue| {
                let dispatcher = Dispatcher::with_policy(catalogue, &base_url, policy);
                dispatcher.dispatch(&request_body, action.as_deref())
            })
        })
        .await
    {
        Ok(answer) => answer,
        Err(error) => {
            context.logger.warn(
                "a control request could not be answered",
                &[("reason", &error.to_string())],
            );
            return fault_response();
        }
    };
    let status = StatusCode::from_u16(answer.status).unwrap_or(StatusCode::INTERNAL_SERVER_ERROR);
    let mut response = Response::new(Body::from(answer.body));
    *response.status_mut() = status;
    response.headers_mut().insert(
        axum::http::header::CONTENT_TYPE,
        HeaderValue::from_static(XML),
    );
    response
}

/// Adds the server-selected live-remux representation to Browse metadata.
///
/// The policy carries the two answers the remux rule needs: whether the user
/// asked for a transcoder **and the client may start one**, and whether the
/// client is one whose quirks the server knows. The rule itself lives in the
/// core, so that the document and the delivery cannot drift apart (`INT-078`).
///
/// The client that is not trusted with a transcoder is a client the server
/// tells the truth to: the document promises the file as it is, and the
/// delivery sends the file as it is (`S-01`).
fn protocol_policy(
    context: &ServerContext,
    user_agent: Option<&str>,
    address: Option<IpAddr>,
) -> phairdlna_core::didl::ProtocolPolicy {
    let profile_matches = context.profiles.match_client(user_agent).is_some();
    if let Some(ip) = address {
        context.set_remux_client(ip, profile_matches);
    }
    let transcode_enabled = context.transcode.enabled && context.trusts(address);
    context
        .profiles
        .protocol_policy_for(user_agent)
        .with_remux_rules(transcode_enabled, profile_matches)
}

/// Whether the request carries the service it is sent to.
///
/// The envelope names the service in its namespace; a request of another
/// service does not belong to this address.
fn request_belongs_to(body: &str, service: &ServiceSpec) -> bool {
    match phairdlna_core::upnp::parse_request(body) {
        Ok(request) => request.service_type == service.definition().service_type,
        // A body the parser refuses is refused by the dispatcher, which knows
        // how to answer with a fault.
        Err(_) => true,
    }
}

/// Answers a request for an event subscription.
///
/// The eventing is not implemented (it is the work of M2). The address is
/// answered, so that a client that follows the description finds a real
/// answer instead of a `404`, and the answer says plainly that the feature is
/// not there yet.
async fn event_subscription() -> Response {
    let mut response = Response::new(Body::from("The event subscription is not implemented yet."));
    *response.status_mut() = StatusCode::NOT_IMPLEMENTED;
    response.headers_mut().insert(
        axum::http::header::CONTENT_TYPE,
        HeaderValue::from_static("text/plain; charset=\"utf-8\""),
    );
    response
}

/// Builds an answer that carries a fault of the protocol.
fn fault_response() -> Response {
    let body = phairdlna_core::upnp::fault_body(500);
    let mut response = Response::new(Body::from(body));
    *response.status_mut() = StatusCode::INTERNAL_SERVER_ERROR;
    response.headers_mut().insert(
        axum::http::header::CONTENT_TYPE,
        HeaderValue::from_static(XML),
    );
    response
}

/// Builds an answer that carries an XML document.
fn xml_response(document: String) -> Response {
    let mut response = Response::new(Body::from(document));
    response.headers_mut().insert(
        axum::http::header::CONTENT_TYPE,
        HeaderValue::from_static(XML),
    );
    response
}

#[cfg(test)]
mod tests {
    use super::{device_icon, fault_response};
    use axum::http::StatusCode;

    #[tokio::test]
    async fn soap_fault_status_matches_its_upnp_error_code() {
        let response = fault_response();
        assert_eq!(response.status(), StatusCode::INTERNAL_SERVER_ERROR);
        let body = axum::body::to_bytes(response.into_body(), usize::MAX)
            .await
            .expect("the SOAP fault body is readable");
        let body = String::from_utf8_lossy(&body);
        assert!(body.contains("<errorCode>500</errorCode>"));
    }

    #[tokio::test]
    async fn advertised_device_icon_is_a_120_pixel_png() {
        let response = device_icon().await;
        assert_eq!(
            response.headers()[axum::http::header::CONTENT_TYPE],
            "image/png"
        );
        let bytes = axum::body::to_bytes(response.into_body(), usize::MAX)
            .await
            .expect("embedded icon body is readable");
        assert_eq!(&bytes[..8], b"\x89PNG\r\n\x1a\n");
        assert_eq!(u32::from_be_bytes(bytes[16..20].try_into().unwrap()), 120);
        assert_eq!(u32::from_be_bytes(bytes[20..24].try_into().unwrap()), 120);
    }
}
