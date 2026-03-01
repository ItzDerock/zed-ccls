use std::collections::HashMap;
use zed_extension_api::{self as zed, serde_json, settings::LspSettings, LanguageServerId, Result};

struct CCLSExtension {}

impl CCLSExtension {
    fn language_server_binary_path(
        &mut self,
        _language_server_id: &LanguageServerId,
        worktree: &zed::Worktree,
    ) -> Result<String> {
        // Check for explicit path override in settings
        if let Ok(lsp_settings) = LspSettings::for_worktree("ccls", worktree) {
            if let Some(binary) = lsp_settings.binary {
                if let Some(path) = binary.path {
                    // If a custom path is provided, we assume it's correct
                    // and don't perform our download/versioning logic.
                    println!("Using CCLS from config.");
                    return Ok(path.clone());
                }
            }
        }

        // Check if the binary is already available in the system's PATH
        if let Some(path) = worktree.which("ccls") {
            println!("CCLS found in PATH: {}", path);
            return Ok(path);
        }

        // CCLS doesn't provide binary releases
        println!("No CCLS binary found!");
        return Err("CCLS Must be installed in PATH.".to_owned());
    }
}

impl zed::Extension for CCLSExtension {
    fn new() -> Self {
        Self {}
    }

    fn language_server_command(
        &mut self,
        language_server_id: &LanguageServerId,
        worktree: &zed::Worktree,
    ) -> Result<zed::Command> {
        // Get args and env from LSP settings first
        let mut args: Vec<String> = Vec::new();
        let mut env: HashMap<String, String> = HashMap::new();

        if let Ok(lsp_settings) = LspSettings::for_worktree("ccls", worktree) {
            if let Some(binary) = lsp_settings.binary {
                if let Some(binary_args) = binary.arguments {
                    args = binary_args;
                }

                if let Some(binary_env) = binary.env {
                    env = binary_env;
                }
            }
        }

        // Get the path to the language server binary
        let command_path = self.language_server_binary_path(language_server_id, worktree)?;

        // Determine environment variables.
        // If environment variables were provided in settings, use those.
        // Otherwise, use shell_env on Mac/Linux as a default.
        if env.is_empty() {
            // Only apply default if no env was set in settings
            let default_env = match zed::current_platform().0 {
                zed::Os::Mac | zed::Os::Linux => worktree.shell_env(),
                zed::Os::Windows => Vec::new(), // Windows doesn't typically need shell_env
            };

            // Convert default_env (Vec<(String, String)>) to HashMap
            for (key, value) in default_env {
                env.insert(key, value);
            }
        }

        Ok(zed::Command {
            command: command_path,
            args,
            env: env.into_iter().collect(),
        })
    }

    fn language_server_workspace_configuration(
        &mut self,
        _language_server_id: &zed::LanguageServerId,
        worktree: &zed::Worktree,
    ) -> Result<Option<serde_json::Value>> {
        // This function provides the `workspace/configuration` response to the language server
        // Get the 'settings' section from the arduino LSP settings in Zed
        let settings = LspSettings::for_worktree("ccls", worktree)
            .ok()
            .and_then(|lsp_settings| lsp_settings.settings.clone())
            .unwrap_or_default();

        Ok(Some(settings))
    }
}

zed::register_extension!(CCLSExtension);
