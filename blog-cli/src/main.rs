use blog_client::{BlogClient, Transport};
use clap::{Args, Parser, Subcommand};
use std::fs;
use std::path::PathBuf;

#[derive(Parser)]
#[command(name = "blog-cli", about = "CLI for blog")]
struct Cli {
    #[arg(short, long, default_value_t = false)]
    grpc: bool,
    #[arg(short, long, default_value = "http://localhost:8080")]
    server: String,
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    Register {
        #[arg(long)]
        username: String,
        #[arg(long)]
        email: String,
        #[arg(long)]
        password: String,
    },
    Login {
        #[arg(long)]
        username: String,
        #[arg(long)]
        password: String,
    },
    Create {
        #[arg(long)]
        title: String,
        #[arg(long)]
        content: String,
    },
    Get {
        #[arg(long)]
        id: i64,
    },
    Update {
        #[arg(long)]
        id: i64,
        #[arg(long)]
        title: String,
        #[arg(long)]
        content: String,
    },
    Delete {
        #[arg(long)]
        id: i64,
    },
    List {
        #[arg(long, default_value_t = 10)]
        limit: i32,
        #[arg(long, default_value_t = 0)]
        offset: i32,
    },
}

const TOKEN_FILE: &str = ".blog_token";

fn load_token() -> Option<String> {
    let path = PathBuf::from(TOKEN_FILE);
    if path.exists() {
        fs::read_to_string(path).ok().map(|s| s.trim().to_string())
    } else {
        None
    }
}

fn save_token(token: &str) -> Result<(), anyhow::Error> {
    fs::write(TOKEN_FILE, token)?;
    Ok(())
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let cli = Cli::parse();
    let transport = if cli.grpc {
        Transport::Grpc(cli.server)
    } else {
        Transport::Http(cli.server)
    };
    let mut client = BlogClient::new(transport).await?;
    if let Some(token) = load_token() {
        client.set_token(token);
    }

    match cli.command {
        Commands::Register {
            username,
            email,
            password,
        } => {
            client.register(&username, &email, &password).await?;
            if let Some(token) = client.get_token() {
                save_token(token)?;
                println!("Registered and logged in. Token saved.");
            }
        }
        Commands::Login { username, password } => {
            client.login(&username, &password).await?;
            if let Some(token) = client.get_token() {
                save_token(token)?;
                println!("Logged in. Token saved.");
            }
        }
        Commands::Create { title, content } => {
            let resp = client.create_post(&title, &content).await?;
            println!("Created post: {}", serde_json::to_string_pretty(&resp)?);
        }
        Commands::Get { id } => {
            let resp = client.get_post(id).await?;
            println!("{}", serde_json::to_string_pretty(&resp)?);
        }
        Commands::Update { id, title, content } => {
            let resp = client.update_post(id, &title, &content).await?;
            println!("Updated: {}", serde_json::to_string_pretty(&resp)?);
        }
        Commands::Delete { id } => {
            client.delete_post(id).await?;
            println!("Deleted post {}", id);
        }
        Commands::List { limit, offset } => {
            let resp = client.list_posts(limit, offset).await?;
            println!("{}", serde_json::to_string_pretty(&resp)?);
        }
    }
    Ok(())
}
