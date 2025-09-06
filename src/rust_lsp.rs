use klyx::LanguageServerId;
use klyx_extension_api::{self as klyx, Result, ToastDuration, settings::LspSettings};

struct RustLspExtension;

impl klyx::Extension for RustLspExtension {
    fn new() -> Self {
        Self
    }

    fn uninstall(&mut self) {
        klyx::show_toast("Removed rust-analyzer", ToastDuration::Short);
    }

    fn language_server_command(
        &mut self,
        _language_server_id: &LanguageServerId,
        worktree: &klyx::Worktree,
    ) -> Result<klyx::Command> {
        match worktree.which("rust-analyzer") {
            Some(path) => Ok(klyx::Command {
                command: path,
                args: vec![],
                env: vec![("RA_LOG".into(), "rust_analyzer=info".into())],
            }),
            None => Err("Unable to find rust-analyzer from worktree".into()),
        }
    }

    fn language_server_initialization_options(
        &mut self,
        server_id: &LanguageServerId,
        worktree: &klyx::Worktree,
    ) -> Result<Option<klyx::serde_json::Value>> {
        let settings = LspSettings::for_worktree(server_id.as_ref(), worktree)
            .ok()
            .and_then(|lsp_settings| lsp_settings.initialization_options.clone())
            .unwrap_or_default();
        Ok(Some(settings))
    }

    fn language_server_workspace_configuration(
        &mut self,
        server_id: &LanguageServerId,
        worktree: &klyx::Worktree,
    ) -> Result<Option<klyx::serde_json::Value>> {
        let settings = LspSettings::for_worktree(server_id.as_ref(), worktree)
            .ok()
            .and_then(|lsp_settings| lsp_settings.settings.clone())
            .unwrap_or_default();
        Ok(Some(settings))
    }
}

klyx::register_extension!(RustLspExtension);
