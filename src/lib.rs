use zed_extension_api::{self as zed, LanguageServerId, Result, settings::LspSettings};

const SERVER_ID: &str = "tp7ls";

struct Tp7Extension;

impl zed::Extension for Tp7Extension {
    fn new() -> Self {
        Tp7Extension
    }

    fn language_server_command(
        &mut self,
        _language_server_id: &LanguageServerId,
        worktree: &zed::Worktree,
    ) -> Result<zed::Command> {
        let settings = LspSettings::for_worktree(SERVER_ID, worktree).ok();
        let binary = settings.and_then(|s| s.binary);

        let args = binary
            .as_ref()
            .and_then(|b| b.arguments.clone())
            .unwrap_or_default();
        let env = binary
            .as_ref()
            .and_then(|b| b.env.clone())
            .map(|m| m.into_iter().collect::<Vec<_>>())
            .unwrap_or_default();

        if let Some(path) = binary.and_then(|b| b.path) {
            return Ok(zed::Command {
                command: path,
                args,
                env,
            });
        }
        if let Some(path) = worktree.which("fpls") {
            return Ok(zed::Command {
                command: path,
                args,
                env,
            });
        }
        Err(
            "Cannot find `fpls` on PATH. Add its directory to PATH or set `lsp.tp7ls.binary.path` \
             in Zed's settings.json to the full path of the `fpls` executable."
                .to_string(),
        )
    }
}

zed::register_extension!(Tp7Extension);
