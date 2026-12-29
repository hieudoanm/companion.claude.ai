mod figlet;

mod cli;
mod tui;

use clap::Parser;
use claude_companion_core::{catalog::Catalog, keys::Store, paths, router::Router, server};
use std::sync::Arc;
use tokio::sync::RwLock;
use tracing_subscriber::EnvFilter;

#[derive(Parser)]
#[command(
    name = "claude-companion",
    version,
    about = "Local OpenAI-compatible proxy for free LLM providers",
    long_about = "Aggregates free-tier LLM providers behind a localhost /v1 endpoint. \
                  Store keys locally, pick a model, point any OpenAI-compatible \
                  client (opencode, curl, your own app) at it."
)]
struct Cli {
    #[command(subcommand)]
    command: Option<Commands>,
}

#[derive(clap::Subcommand)]
enum Commands {
    /// Run the local proxy server (default command behavior).
    Serve(cli::ServeArgs),
    /// Manage stored provider API keys.
    Keys(cli::KeysArgs),
    /// List models across all configured providers.
    Models(cli::ModelsArgs),
    /// List supported providers and where to get free keys.
    Providers,
    /// Write agent config: OpenCode provider+auth or Claude Code settings.
    #[command(visible_alias = "opencode")]
    Setup(cli::SetupArgs),
    /// Check local setup: keys, catalog, agent wiring.
    Doctor,
    /// Show hardware specs and which local open models fit this machine.
    System,
    /// Show token usage totals (today / month / all time, per provider).
    Usage(cli::UsageArgs),
    /// Manage per-provider token caps shown next to usage.
    Quota(cli::QuotaArgs),
    /// Interactive chat TUI over the local router.
    Tui(cli::TuiArgs),
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    eprintln!("{}", figlet::self_banner());
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::try_from_default_env().unwrap_or_else(|_| "info".into()))
        .init();

    let cli = Cli::parse();
    match cli
        .command
        .unwrap_or(Commands::Serve(cli::ServeArgs::default()))
    {
        Commands::Serve(args) => cli::serve(args).await,
        Commands::Keys(args) => cli::keys(args).await,
        Commands::Models(args) => cli::models(args).await,
        Commands::Providers => cli::providers(),
        Commands::Setup(args) => cli::setup(args).await,
        Commands::Doctor => cli::doctor().await,
        Commands::System => cli::system(),
        Commands::Usage(args) => cli::usage(args),
        Commands::Quota(args) => cli::quota(args),
        Commands::Tui(args) => cli::tui(args).await,
    }
}

pub(crate) async fn shared_state() -> anyhow::Result<server::AppState> {
    paths::ensure_data_dir()?;
    let store = Store::load()?;
    let catalog = Arc::new(Catalog::new());
    Ok(server::AppState {
        catalog: catalog.clone(),
        router: Arc::new(Router::new(catalog)),
        store: Arc::new(RwLock::new(store)),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use clap::Parser;

    fn parse(args: &[&str]) -> Commands {
        Cli::try_parse_from(args).unwrap().command.unwrap()
    }

    #[test]
    fn parse_all_subcommands() {
        assert!(matches!(
            parse(&["claude-companion", "serve", "--port", "9999"]),
            Commands::Serve(a) if a.port == 9999 && a.host == "127.0.0.1"
        ));
        assert!(matches!(
            parse(&["claude-companion", "keys", "list"]),
            Commands::Keys(_)
        ));
        assert!(matches!(
            parse(&[
                "claude-companion",
                "keys",
                "add",
                "groq",
                "gsk-x",
                "--label",
                "w"
            ]),
            Commands::Keys(_)
        ));
        assert!(matches!(
            parse(&[
                "claude-companion",
                "models",
                "--refresh",
                "--provider",
                "groq"
            ]),
            Commands::Models(_)
        ));
        assert!(matches!(
            parse(&["claude-companion", "providers"]),
            Commands::Providers
        ));
        assert!(matches!(
            parse(&[
                "claude-companion",
                "setup",
                "--agent",
                "opencode",
                "--dry-run"
            ]),
            Commands::Setup(_)
        ));
        // visible_alias: `opencode` maps to Setup.
        assert!(matches!(
            parse(&["claude-companion", "opencode"]),
            Commands::Setup(_)
        ));
        assert!(matches!(
            parse(&["claude-companion", "doctor"]),
            Commands::Doctor
        ));
        assert!(matches!(
            parse(&["claude-companion", "system"]),
            Commands::System
        ));
        assert!(matches!(
            parse(&["claude-companion", "models", "--local"]),
            Commands::Models(a) if a.local
        ));
        assert!(matches!(
            parse(&["claude-companion", "usage", "--json"]),
            Commands::Usage(_)
        ));
        assert!(matches!(
            parse(&["claude-companion", "quota", "list"]),
            Commands::Quota(_)
        ));
        assert!(matches!(
            parse(&["claude-companion", "tui", "--model", "gpt-x"]),
            Commands::Tui(_)
        ));
    }

    #[test]
    fn no_subcommand_defaults_to_serve() {
        let cli = Cli::try_parse_from(["claude-companion"]).unwrap();
        assert!(cli.command.is_none());
        // main() substitutes ServeArgs::default() — verify defaults here.
        let args = cli::ServeArgs::default();
        assert_eq!(args.port, cli::DEFAULT_PORT);
        assert_eq!(args.host, cli::DEFAULT_HOST);
        assert!(!args.refresh);
    }

    #[test]
    fn invalid_provider_value_still_parses() {
        // clap doesn't validate provider names — parse succeeds, the
        // handler errors later. Pin that behavior.
        assert!(
            Cli::try_parse_from(["claude-companion", "keys", "add", "not-a-provider", "k"]).is_ok()
        );
        assert!(Cli::try_parse_from(["claude-companion", "bogus-subcommand"]).is_err());
    }

    #[tokio::test]
    async fn shared_state_builds_working_app_state() {
        let state = shared_state().await.unwrap();
        // Store loads (empty or populated), catalog starts empty, router
        // is wired to the same catalog.
        let _ = state.store.read().await.all().len();
        assert!(state.catalog.models().await.is_empty());
    }
}
