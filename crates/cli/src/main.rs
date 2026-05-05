use anyhow::Result;
use auto_policy::{Capability, RuntimeKind};
use clap::{Parser, Subcommand, ValueEnum};
use std::path::PathBuf;

#[derive(Debug, Parser)]
#[command(name = "auto")]
#[command(version)]
#[command(about = "Production CLI foundation for import, plugin, and eval workflows")]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Debug, Subcommand)]
enum Command {
    /// Inspect an existing project and print a machine-readable profile.
    Import {
        /// Path to the project to inspect.
        #[arg(default_value = ".")]
        path: PathBuf,
    },
    /// Show plugin policy decisions.
    Policy {
        #[command(subcommand)]
        command: PolicyCommand,
    },
    /// Plugin management commands.
    Plugin {
        #[command(subcommand)]
        command: PluginCommand,
    },
    /// Print the required eval checks.
    Eval,
}

#[derive(Debug, Subcommand)]
enum PolicyCommand {
    /// Explain the policy decision for a given runtime and requested capabilities.
    Explain {
        /// The runtime environment for the plugin.
        #[arg(value_enum)]
        runtime: RuntimeArg,
        /// One or more capabilities to check against the policy.
        #[arg(long = "capability", short = 'c')]
        capabilities: Vec<CapabilityArg>,
    },
}

#[derive(Debug, Subcommand)]
enum PluginCommand {
    /// List all installed plugins.
    List,
}

#[derive(Debug, Clone, ValueEnum)]
enum RuntimeArg {
    /// WebAssembly-based isolated plugin runtime.
    Wasm,
    /// Subprocess-based RPC plugin runtime.
    Rpc,
}

#[derive(Debug, Clone, ValueEnum)]
enum CapabilityArg {
    /// Read access to the project workspace.
    ReadWorkspace,
    /// Write access to the project workspace.
    WriteWorkspace,
    /// Unrestricted network access.
    Network,
    /// Ability to spawn subprocesses.
    SpawnProcess,
    /// Access to sensitive environment variables or secrets.
    ReadSecrets,
}

fn main() -> Result<()> {
    auto_telemetry::init();
    let cli = Cli::parse();

    match cli.command {
        Command::Import { path } => {
            let profile = auto_app::import_profile(&path)?;
            println!("{}", serde_json::to_string_pretty(&profile)?);
        }
        Command::Policy { command } => match command {
            PolicyCommand::Explain {
                runtime,
                capabilities,
            } => {
                let runtime = match runtime {
                    RuntimeArg::Wasm => RuntimeKind::Wasm,
                    RuntimeArg::Rpc => RuntimeKind::Rpc,
                };
                let capabilities = capabilities.into_iter().map(Into::into).collect::<Vec<_>>();
                println!("{}", auto_app::policy_explanation(runtime, &capabilities));
            }
        },
        Command::Plugin { command } => match command {
            PluginCommand::List => {
                println!("[]");
            }
        },
        Command::Eval => {
            println!("{}", auto_app::required_eval_checks_json()?);
        }
    }

    Ok(())
}

impl From<CapabilityArg> for Capability {
    fn from(value: CapabilityArg) -> Self {
        match value {
            CapabilityArg::ReadWorkspace => Capability::ReadWorkspace,
            CapabilityArg::WriteWorkspace => Capability::WriteWorkspace,
            CapabilityArg::Network => Capability::Network,
            CapabilityArg::SpawnProcess => Capability::SpawnProcess,
            CapabilityArg::ReadSecrets => Capability::ReadSecrets,
        }
    }
}
