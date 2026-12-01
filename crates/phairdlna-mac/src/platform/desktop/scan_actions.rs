//! Worker commands for starting and cancelling a library scan.

use crate::actions::MenuAction;
use crate::ipc::client::ClientError;
use crate::worker::Command;

use super::Desktop;

impl Desktop {
    /// Asks the worker to start or cancel the scan represented by the action.
    pub(super) fn ask_worker(&mut self, action: MenuAction) {
        if !matches!(action, MenuAction::RescanLibrary | MenuAction::CancelScan) {
            return;
        }
        let cancelling = self.app.snapshot().state == crate::model::ServerState::Scanning;
        let command = if cancelling {
            Command::CancelRescan
        } else {
            Command::Rescan
        };
        if !self.worker.ask(command) {
            self.refuse_scan_command(cancelling);
        }
    }

    /// Shows why the worker did not accept a scan command.
    fn refuse_scan_command(&mut self, cancelling: bool) {
        if cancelling {
            self.app
                .set_notice(self.app.localized_text("notice.scan_cancel_idle"));
        } else {
            self.app.take_failed_rescan(&ClientError::Busy);
        }
        self.write();
    }
}
