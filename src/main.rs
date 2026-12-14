mod api_client;

use std::collections::BTreeMap;

use self::api_client::Api as _;
use self::api_client::ApiClient;
use self::api_client::CalculateRam;
use self::api_client::DeleteFile;
use self::api_client::GetAllFileMetadata;
use self::api_client::GetAllFiles;
use self::api_client::GetAllFilesResult;
use self::api_client::GetAllServers;
use self::api_client::GetDefinitionFile;
use self::api_client::GetFile;
use self::api_client::GetFileMetadata;
use self::api_client::GetFileNames;
use self::api_client::GetSaveFile;
use self::api_client::PushFile;

#[derive(Clone)]
struct AppState {
    /// The current connection. `None` while Bitburner is not connected.
    client: ::tokio::sync::watch::Sender<Option<std::sync::Arc<ApiClient>>>,
}

async fn handler(
    ws: ::axum::extract::ws::WebSocketUpgrade,
    ::axum::extract::State(state): ::axum::extract::State<AppState>,
) -> ::axum::response::Response<::axum::body::Body> {
    ws.on_upgrade(|socket| handle_socket(socket, state))
}

async fn handle_socket(socket: ::axum::extract::ws::WebSocket, state: AppState) {
    // bbb server --dir . --port 37601
    // bbb download --port 37601 (remote (bitburner) -> local)
    // bbb upload   --port 37601 (local -> remote (bitburner))

    let client = std::sync::Arc::new(ApiClient::new(socket));

    // download
    // for (remote_filename, remote_content) in &current_remote_files {
    //     let path = std::path::PathBuf::from("bbb")
    //         .canonicalize()
    //         .expect("FIXME")
    //         .join(remote_filename);
    //     let dir = path.parent().expect("FIXME");
    //     std::fs::create_dir_all(dir).expect("FIXME");
    //     std::fs::write(path, remote_content).unwrap();
    //     current_local_files.insert(remote_filename.clone(), remote_content.clone());
    // }

    state.client.send_replace(Some(client.clone()));
    client.closed().await;
    println!("disconnected");
    state.client.send_if_modified(|current| match current {
        None => false,
        Some(current_client) => match std::sync::Arc::ptr_eq(current_client, &client) {
            // A newer connection has replaced this one.
            false => false,
            true => {
                *current = None;
                true
            }
        },
    });
}

/// Instructions to `watch_loop`.
#[derive(Debug, PartialEq)]
enum Command {
    /// Writes remote files that are missing or different locally.
    Download,
    /// Turns auto-push on or off.
    SetAutoPush(bool),
    /// Pushes local files that are missing or different on the remote.
    Upload,
}

const COMMANDS_HELP: &str = "commands: download, upload, auto-push on, auto-push off";

/// Parses a line of the standard input into a `Command`.
fn parse_command(line: &str) -> Option<Command> {
    match line.trim() {
        "download" => Some(Command::Download),
        "auto-push on" => Some(Command::SetAutoPush(true)),
        "auto-push off" => Some(Command::SetAutoPush(false)),
        "upload" => Some(Command::Upload),
        _ => None,
    }
}

/// Reads commands from the standard input and sends them to `watch_loop`.
///
/// Blocks until the standard input reaches EOF or `watch_loop` stops. Run it on a dedicated thread.
fn read_commands(command_tx: ::tokio::sync::mpsc::Sender<Command>) {
    for line_result in std::io::stdin().lines() {
        let line = match line_result {
            Err(e) => {
                eprintln!("stdin read failed: {}", e);
                break;
            }
            Ok(line) => line,
        };
        match parse_command(&line) {
            None => eprintln!("unknown command: {:?} ({})", line, COMMANDS_HELP),
            Some(command) => match command_tx.blocking_send(command) {
                // `watch_loop` has stopped.
                Err(_) => break,
                Ok(()) => {
                    // do nothing
                }
            },
        }
    }
}

/// Pushes local changes to the current connection while `auto_push` is on.
///
/// Changes made while auto-push is off or Bitburner is not connected are not pushed.
/// Shows the diff when Bitburner connects.
/// Stops when all senders of `command_rx` are dropped.
async fn watch_loop(
    dir: std::path::PathBuf,
    mut rx: ::tokio::sync::broadcast::Receiver<::notify::Event>,
    mut client_rx: ::tokio::sync::watch::Receiver<Option<std::sync::Arc<ApiClient>>>,
    mut command_rx: ::tokio::sync::mpsc::Receiver<Command>,
    mut auto_push: bool,
) {
    print_auto_push(auto_push);
    // `false` after the sender of `client_rx` is dropped (no more connections come).
    let mut client_tx_alive = true;
    loop {
        // `broadcast::Receiver::recv`, `watch::Receiver::changed` and `mpsc::Receiver::recv` are cancel-safe.
        let event = ::tokio::select! {
            event_result = rx.recv() => match event_result {
                Ok(event) => event,
                Err(::tokio::sync::broadcast::error::RecvError::Lagged(skipped)) => {
                    // TODO: resync all files
                    eprintln!("{} file system events skipped (lagged)", skipped);
                    continue;
                }
                Err(::tokio::sync::broadcast::error::RecvError::Closed) => break,
            },
            changed = client_rx.changed(), if client_tx_alive => {
                match changed {
                    Err(_) => client_tx_alive = false,
                    Ok(()) => {
                        // Clone so that the lock of `client_rx` is not held across `.await`.
                        let client = client_rx.borrow().clone();
                        match client {
                            None => {
                                // do nothing (disconnected)
                            }
                            Some(client) => match fetch_diff(&dir, &client).await {
                                Err(e) => eprintln!("diff failed: {}", e),
                                Ok(diff) => print_diff(&diff),
                            },
                        }
                    }
                }
                continue;
            },
            command = command_rx.recv() => match command {
                None => break,
                Some(Command::Download) => {
                    // Clone so that the lock of `client_rx` is not held across `.await`.
                    let client = client_rx.borrow().clone();
                    match client {
                        None => eprintln!("download skipped (not connected)"),
                        Some(client) => match download(&dir, &client).await {
                            Err(e) => eprintln!("download failed: {}", e),
                            Ok(()) => println!("download done"),
                        },
                    }
                    continue;
                }
                Some(Command::SetAutoPush(value)) => {
                    auto_push = value;
                    print_auto_push(auto_push);
                    match auto_push {
                        false => {
                            // do nothing
                        }
                        true => {
                            // Changes made while auto-push was off are not pushed. Show them instead.
                            // Clone so that the lock of `client_rx` is not held across `.await`.
                            let client = client_rx.borrow().clone();
                            match client {
                                None => {
                                    // do nothing (not connected)
                                }
                                Some(client) => match fetch_diff(&dir, &client).await {
                                    Err(e) => eprintln!("diff failed: {}", e),
                                    Ok(diff) => print_diff(&diff),
                                },
                            }
                        }
                    }
                    continue;
                }
                Some(Command::Upload) => {
                    // Clone so that the lock of `client_rx` is not held across `.await`.
                    let client = client_rx.borrow().clone();
                    match client {
                        None => eprintln!("upload skipped (not connected)"),
                        Some(client) => match upload(&dir, &client).await {
                            Err(e) => eprintln!("upload failed: {}", e),
                            Ok(()) => println!("upload done"),
                        },
                    }
                    continue;
                }
            },
        };
        match auto_push {
            false => {
                // do nothing (auto-push is off)
            }
            true => {
                // Clone so that the lock of `client_rx` is not held across `.await`.
                let client = client_rx.borrow().clone();
                match client {
                    None => {
                        // do nothing (not connected)
                    }
                    Some(client) => {
                        for op in to_ops(&dir, &event) {
                            apply_op(&client, op).await;
                        }
                    }
                }
            }
        }
    }
}

fn print_auto_push(auto_push: bool) {
    println!(
        "auto-push: {}",
        match auto_push {
            false => "off",
            true => "on",
        }
    );
}

/// Fetches all files on the remote, keyed by filename.
async fn fetch_remote_files(
    client: &ApiClient,
) -> Result<BTreeMap<String, String>, Box<dyn std::error::Error + Send + Sync>> {
    let GetAllFilesResult(files) = client
        .call(GetAllFiles {
            server: "home".to_string(),
        })
        .await?;
    Ok(files
        .into_iter()
        .map(|it| (it.filename, it.content))
        .collect())
}

/// Reads the files in `dir` and fetches the files on the remote, both keyed by filename.
///
/// Returns `(local_files, remote_files)`.
async fn fetch_local_and_remote_files(
    dir: &std::path::Path,
    client: &ApiClient,
) -> Result<
    (BTreeMap<String, String>, BTreeMap<String, String>),
    Box<dyn std::error::Error + Send + Sync>,
> {
    let remote_files = fetch_remote_files(client).await?;
    let local_files = read_dir_recursive(dir)?
        .into_iter()
        .collect::<BTreeMap<String, String>>();
    Ok((local_files, remote_files))
}

/// Compares the files in `dir` with the files on the remote.
async fn fetch_diff(
    dir: &std::path::Path,
    client: &ApiClient,
) -> Result<Diff, Box<dyn std::error::Error + Send + Sync>> {
    let (local_files, remote_files) = fetch_local_and_remote_files(dir, client).await?;
    Ok(diff(&local_files, &remote_files))
}

/// Pushes the files in `dir` that are missing or different on the remote.
///
/// Files that exist only on the remote are not deleted. Failures to push are logged and not returned.
async fn upload(
    dir: &std::path::Path,
    client: &ApiClient,
) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let (mut local_files, remote_files) = fetch_local_and_remote_files(dir, client).await?;
    let Diff {
        differ,
        local_only,
        remote_only: _,
    } = diff(&local_files, &remote_files);
    for filename in local_only.into_iter().chain(differ) {
        match local_files.remove(&filename) {
            None => {
                // do nothing (`diff` returns only filenames in `local_files`)
            }
            Some(content) => apply_op(client, Op::Push(filename, content)).await,
        }
    }
    Ok(())
}

/// Writes the files on the remote that are missing or different in `dir`.
///
/// Local files that do not exist on the remote are not deleted. Failures to write are logged and not returned.
async fn download(
    dir: &std::path::Path,
    client: &ApiClient,
) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let (local_files, mut remote_files) = fetch_local_and_remote_files(dir, client).await?;
    let Diff {
        differ,
        local_only: _,
        remote_only,
    } = diff(&local_files, &remote_files);
    for filename in remote_only.into_iter().chain(differ) {
        match remote_files.remove(&filename) {
            None => {
                // do nothing (`diff` returns only filenames in `remote_files`)
            }
            Some(content) => write_local_file(dir, &filename, &content),
        }
    }
    Ok(())
}

/// Writes `content` to the local file for the remote `filename`. Errors are logged and not returned.
fn write_local_file(dir: &std::path::Path, filename: &str, content: &str) {
    match to_local_path(dir, filename) {
        None => eprintln!("{:?} skipped (not a sync target)", filename),
        Some(path) => {
            let result = path
                .parent()
                .map_or(Ok(()), std::fs::create_dir_all)
                .and_then(|()| std::fs::write(&path, content));
            match result {
                Err(e) => eprintln!("{:?} write failed: {}", filename, e),
                Ok(()) => println!("{:?} (local written)", filename),
            }
        }
    }
}

/// Returns the local path for the remote `filename`.
///
/// Returns `None` if `filename` is not a sync target or may point outside `dir` (e.g. `../a.js`, `/a.js`).
fn to_local_path(dir: &std::path::Path, filename: &str) -> Option<std::path::PathBuf> {
    let path = std::path::Path::new(filename);
    if !has_sync_target_extension(path) {
        return None;
    }
    for component in path.components() {
        match component {
            std::path::Component::Normal(_) => {
                // do nothing
            }
            std::path::Component::CurDir
            | std::path::Component::ParentDir
            | std::path::Component::Prefix(_)
            | std::path::Component::RootDir => return None,
        }
    }
    Some(dir.join(path))
}

fn print_diff(diff: &Diff) {
    for filename in &diff.differ {
        println!("{:?} (local != remote)", filename);
    }
    for filename in &diff.local_only {
        println!("{:?} (remote none)", filename);
    }
    for filename in &diff.remote_only {
        println!("(local none) {:?}", filename);
    }
}

/// Applies `op` to the remote. Errors are logged and not returned.
async fn apply_op(client: &ApiClient, op: Op) {
    match op {
        Op::Delete(filename) => {
            match client
                .call(DeleteFile {
                    filename: filename.clone(),
                    server: "home".to_string(),
                })
                .await
            {
                Ok(_) => {
                    println!("{:?} (remote deleted)", filename);
                }
                Err(e) => println!("Error deleting file: {:?}", e),
            }
        }
        Op::Push(filename, content) => {
            match client
                .call(PushFile {
                    filename: filename.clone(),
                    content,
                    server: "home".to_string(),
                })
                .await
            {
                Ok(_) => {
                    println!("{:?} (remote pushed)", filename);
                }
                Err(e) => eprintln!("Failed to push file: {}", e),
            }
        }
    }
}

// async fn handle_socket(socket: ::axum::extract::ws::WebSocket) {
//     let client = ApiClient::new(socket);

//     match client.call(GetAllServers).await {
//         Err(e) => println!("Error {:?}", e),
//         Ok(x) => {
//             println!("GetAllServers result: {:#?}", x);
//         }
//     }

//     match client
//         .call(GetAllFiles {
//             server: "home".to_string(),
//         })
//         .await
//     {
//         Err(e) => println!("Error {:?}", e),
//         Ok(x) => {
//             println!("GetAllFiles result: {:#?}", x);
//         }
//     }

//     match client
//         .call(GetAllFileMetadata {
//             server: "home".to_string(),
//         })
//         .await
//     {
//         Err(e) => println!("Error {:?}", e),
//         Ok(x) => {
//             println!("GetAllFileMetadata result: {:#?}", x);
//         }
//     }

//     match client.call(GetSaveFile).await {
//         Err(e) => println!("Error {:?}", e),
//         Ok(x) => {
//             println!("GetSaveFile result: {:#?}", x);
//         }
//     }

//     match client.call(GetDefinitionFile).await {
//         Err(e) => println!("Error {:?}", e),
//         Ok(x) => {
//             println!("GetDefinitionFile result: {:#?}", x);
//         }
//     }

//     match client
//         .call(GetFileNames {
//             server: "home".to_string(),
//         })
//         .await
//     {
//         Err(e) => println!("Error {:?}", e),
//         Ok(x) => {
//             println!("GetFileNames result: {:#?}", x);
//         }
//     }

//     match client
//         .call(PushFile {
//             server: "home".to_string(),
//             filename: "xxx.js".to_string(),
//             content: "console.log('Hello, world!');".to_string(),
//         })
//         .await
//     {
//         Err(e) => println!("Error {:?}", e),
//         Ok(x) => {
//             println!("PushFile result: {:#?}", x);
//         }
//     }

//     match client
//         .call(GetFile {
//             server: "home".to_string(),
//             filename: "xxx.js".to_string(),
//         })
//         .await
//     {
//         Err(e) => println!("Error {:?}", e),
//         Ok(x) => {
//             println!("GetFile result: {:#?}", x);
//         }
//     }

//     match client
//         .call(GetFileMetadata {
//             server: "home".to_string(),
//             filename: "xxx.js".to_string(),
//         })
//         .await
//     {
//         Err(e) => println!("Error {:?}", e),
//         Ok(x) => {
//             println!("GetFileMetadata result: {:#?}", x);
//         }
//     }

//     match client
//         .call(CalculateRam {
//             server: "home".to_string(),
//             filename: "xxx.js".to_string(),
//         })
//         .await
//     {
//         Err(e) => println!("Error {:?}", e),
//         Ok(x) => {
//             println!("CalculateRam result: {:#?}", x);
//         }
//     }

//     match client
//         .call(DeleteFile {
//             server: "home".to_string(),
//             filename: "xxx.js".to_string(),
//         })
//         .await
//     {
//         Err(e) => println!("Error {:?}", e),
//         Ok(x) => {
//             println!("DeleteFile result: {:#?}", x);
//         }
//     }
// }

fn router() -> ::axum::Router<AppState> {
    ::axum::Router::new().route("/", ::axum::routing::any(handler))
}

#[derive(Debug, ::clap::Parser)]
struct Args {
    /// Push local changes to Bitburner automatically.
    #[arg(long)]
    auto_push: bool,

    /// Address to listen on. Use 0.0.0.0 to accept connections from other hosts.
    #[arg(long, default_value = "127.0.0.1")]
    host: std::net::IpAddr,

    /// Port to listen on. 0 lets the OS assign an available port.
    #[arg(long, env = "PORT", default_value_t = 0)]
    port: u16,

    /// Directory to watch and sync.
    #[arg(long, default_value = ".")]
    dir: std::path::PathBuf,
}

#[::tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    use ::clap::Parser as _;
    use ::notify::Watcher as _;

    let args = Args::parse();

    // Canonicalize so that it matches the (absolute) paths in file system events.
    let dir = args.dir.canonicalize()?;

    let (tx, rx) = ::tokio::sync::broadcast::channel::<::notify::Event>(256);

    let watcher_tx = tx.clone();
    let mut watcher =
        ::notify::recommended_watcher(move |res: ::notify::Result<::notify::Event>| match res {
            Ok(event) => {
                // `send` fails only when there are no subscribers (`watch_loop` has stopped).
                let _ = watcher_tx.send(event);
            }
            Err(e) => eprintln!("watch error: {:?}", e),
        })?;
    watcher.watch(&dir, ::notify::RecursiveMode::Recursive)?;
    println!("watching {:?}", dir);

    let (client, client_rx) = ::tokio::sync::watch::channel(None);
    // Keep `command_tx` until the server stops, or `watch_loop` stops.
    let (command_tx, command_rx) = ::tokio::sync::mpsc::channel(16);
    ::tokio::spawn(watch_loop(dir, rx, client_rx, command_rx, args.auto_push));
    // Pass a clone so that `watch_loop` keeps running after the standard input reaches EOF.
    let stdin_command_tx = command_tx.clone();
    std::thread::spawn(move || read_commands(stdin_command_tx));
    println!("{}", COMMANDS_HELP);
    let router = router().with_state(AppState { client });
    let listener = ::tokio::net::TcpListener::bind((args.host, args.port)).await?;
    println!("listening on {}", listener.local_addr()?);
    ::axum::serve(listener, router).await?;
    drop(command_tx);
    Ok(())
}

#[derive(Debug, PartialEq)]
enum Op {
    Delete(String),
    Push(String, String),
}

/// Converts a file system event into operations on the remote.
fn to_ops(dir: &std::path::Path, event: &::notify::Event) -> Vec<Op> {
    match event.kind {
        ::notify::EventKind::Any | ::notify::EventKind::Access(_) | ::notify::EventKind::Other => {
            // do nothing
            vec![]
        }
        ::notify::EventKind::Create(create_kind) => match create_kind {
            ::notify::event::CreateKind::Any
            | ::notify::event::CreateKind::Folder
            | ::notify::event::CreateKind::Other => {
                // do nothing
                vec![]
            }
            ::notify::event::CreateKind::File => to_push_ops(dir, &event.paths),
        },
        ::notify::EventKind::Modify(modify_kind) => match modify_kind {
            ::notify::event::ModifyKind::Any | ::notify::event::ModifyKind::Other => {
                // do nothing
                vec![]
            }
            ::notify::event::ModifyKind::Data(_) => to_push_ops(dir, &event.paths),
            ::notify::event::ModifyKind::Metadata(_) => {
                // TODO
                vec![]
            }
            ::notify::event::ModifyKind::Name(rename_mode) => match rename_mode {
                ::notify::event::RenameMode::To => to_push_ops(dir, &event.paths),
                ::notify::event::RenameMode::From => to_delete_ops(dir, &event.paths),
                ::notify::event::RenameMode::Any
                | ::notify::event::RenameMode::Both
                | ::notify::event::RenameMode::Other => {
                    // do nothing
                    vec![]
                }
            },
        },
        ::notify::EventKind::Remove(remove_kind) => match remove_kind {
            ::notify::event::RemoveKind::Any
            | ::notify::event::RemoveKind::Folder
            | ::notify::event::RemoveKind::Other => {
                // do nothing
                vec![]
            }
            ::notify::event::RemoveKind::File => to_delete_ops(dir, &event.paths),
        },
    }
}

/// Returns `Op::Push` with the current content for each sync target in `paths`.
///
/// Files that cannot be read (e.g. already removed) are skipped.
fn to_push_ops(dir: &std::path::Path, paths: &[std::path::PathBuf]) -> Vec<Op> {
    let mut ops = vec![];
    for path in paths {
        match to_sync_target_filename(dir, path) {
            None => {
                // do nothing
            }
            Some(filename) => match std::fs::read_to_string(path) {
                Err(e) => {
                    eprintln!("{:?} read failed (skipped): {}", path, e);
                }
                Ok(content) => {
                    ops.push(Op::Push(filename, content));
                }
            },
        }
    }
    ops
}

/// Returns `Op::Delete` for each sync target in `paths`.
fn to_delete_ops(dir: &std::path::Path, paths: &[std::path::PathBuf]) -> Vec<Op> {
    paths
        .iter()
        .filter_map(|path| to_sync_target_filename(dir, path))
        .map(Op::Delete)
        .collect()
}

/// Differences between local and remote files. Each list is sorted by filename.
#[derive(Debug, PartialEq)]
struct Diff {
    /// Files that exist on both sides with different contents.
    differ: Vec<String>,
    /// Files that exist only on the local side.
    local_only: Vec<String>,
    /// Files that exist only on the remote side.
    remote_only: Vec<String>,
}

/// Compares local and remote files, both keyed by filename.
fn diff(local: &BTreeMap<String, String>, remote: &BTreeMap<String, String>) -> Diff {
    let mut differ = vec![];
    let mut local_only = vec![];
    for (filename, local_content) in local {
        match remote.get(filename) {
            None => local_only.push(filename.clone()),
            Some(remote_content) => {
                if local_content != remote_content {
                    differ.push(filename.clone());
                }
            }
        }
    }
    let remote_only = remote
        .keys()
        .filter(|filename| !local.contains_key(*filename))
        .cloned()
        .collect();
    Diff {
        differ,
        local_only,
        remote_only,
    }
}

/// Returns `true` if `path` has an extension accepted by Bitburner.
fn has_sync_target_extension(path: &std::path::Path) -> bool {
    // Extensions accepted by Bitburner (see `validScriptExtensions` and `validTextExtensions` in bitburner-src).
    const SYNC_TARGET_EXTENSIONS: [&str; 8] =
        ["js", "jsx", "ts", "tsx", "script", "txt", "json", "css"];
    path.extension()
        .and_then(|it| it.to_str())
        .is_some_and(|it| SYNC_TARGET_EXTENSIONS.contains(&it))
}

/// Returns the remote filename if `path` is a sync target.
fn to_sync_target_filename(dir: &std::path::Path, path: &std::path::Path) -> Option<String> {
    if !has_sync_target_extension(path) {
        println!("{:?} skipped", path);
        return None;
    }
    path.strip_prefix(dir)
        .expect("entry path starts with base_path")
        .to_str()
        .map(|it| it.to_string())
}

fn read_dir_recursive<P: AsRef<std::path::Path>>(
    path: P,
) -> std::io::Result<Vec<(String, String)>> {
    fn f(
        base_path: &std::path::Path,
        path: &std::path::Path,
        entries: &mut Vec<(String, String)>,
    ) -> std::io::Result<()> {
        for entry in std::fs::read_dir(path)? {
            let entry = entry?;
            let file_type = entry.file_type()?;
            if file_type.is_dir() {
                f(base_path, &entry.path(), entries)?;
            } else if file_type.is_file() {
                if !has_sync_target_extension(&entry.path()) {
                    continue;
                }
                match entry
                    .path()
                    .strip_prefix(base_path)
                    .expect("entry path starts with base_path")
                    .to_str()
                {
                    None => continue,
                    Some(entry_path) => {
                        match std::fs::read_to_string(entry.path()) {
                            Ok(content) => {
                                entries.push((entry_path.to_string(), content));
                            }
                            Err(_) => {
                                // skip this file if it cannot be read
                            }
                        }
                    }
                }
            } else {
                // do nothing
            }
        }
        Ok(())
    }

    let mut entries = Vec::new();
    let path = path.as_ref();
    let path = path.canonicalize()?;
    f(&path, &path, &mut entries)?;
    Ok(entries)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_read_dir_recursive() -> ::anyhow::Result<()> {
        let temp_dir = ::tempfile::tempdir()?;
        std::fs::create_dir_all(temp_dir.path().join("bbb"))?;
        std::fs::write(temp_dir.path().join("bbb").join("file1.txt"), "content1")?;
        std::fs::write(temp_dir.path().join("bbb").join("file2.txt"), "content2")?;
        let mut files = read_dir_recursive(temp_dir.path().join("bbb"))?;
        // `read_dir` does not guarantee any order.
        files.sort();
        assert_eq!(
            files,
            vec![
                ("file1.txt".to_string(), "content1".to_string()),
                ("file2.txt".to_string(), "content2".to_string())
            ]
        );
        Ok(())
    }

    #[test]
    fn test_read_dir_recursive_skips_non_sync_target_extensions() -> ::anyhow::Result<()> {
        let temp_dir = ::tempfile::tempdir()?;
        std::fs::write(temp_dir.path().join("file1.js"), "content1")?;
        std::fs::write(temp_dir.path().join("file2.md"), "content2")?;
        std::fs::write(temp_dir.path().join(".gitignore"), "content3")?;
        let files = read_dir_recursive(temp_dir.path())?;
        assert_eq!(
            files,
            vec![("file1.js".to_string(), "content1".to_string())]
        );
        Ok(())
    }

    #[test]
    fn test_has_sync_target_extension() {
        for path in [
            "a.js", "a.jsx", "a.ts", "a.tsx", "a.script", "a.txt", "a.json", "a.css", "d/a.js",
        ] {
            assert!(
                has_sync_target_extension(std::path::Path::new(path)),
                "{path}"
            );
        }
        for path in ["a", "a.md", "a.JS", ".gitignore", "a.js.swp", "a.js~"] {
            assert!(
                !has_sync_target_extension(std::path::Path::new(path)),
                "{path}"
            );
        }
    }

    /// Returns a canonicalized temporary directory, like the directory passed to `watch_loop`.
    fn canonical_temp_dir() -> ::anyhow::Result<(::tempfile::TempDir, std::path::PathBuf)> {
        let temp_dir = ::tempfile::tempdir()?;
        let dir = temp_dir.path().canonicalize()?;
        Ok((temp_dir, dir))
    }

    fn event(kind: ::notify::EventKind, path: std::path::PathBuf) -> ::notify::Event {
        ::notify::Event::new(kind).add_path(path)
    }

    #[test]
    fn test_to_ops_push() -> ::anyhow::Result<()> {
        let (_temp_dir, dir) = canonical_temp_dir()?;
        std::fs::create_dir_all(dir.join("sub"))?;
        std::fs::write(dir.join("a.js"), "content-a")?;
        std::fs::write(dir.join("sub").join("b.ts"), "content-b")?;
        for kind in [
            ::notify::EventKind::Create(::notify::event::CreateKind::File),
            ::notify::EventKind::Modify(::notify::event::ModifyKind::Data(
                ::notify::event::DataChange::Any,
            )),
            ::notify::EventKind::Modify(::notify::event::ModifyKind::Name(
                ::notify::event::RenameMode::To,
            )),
        ] {
            assert_eq!(
                to_ops(&dir, &event(kind, dir.join("a.js"))),
                vec![Op::Push("a.js".to_string(), "content-a".to_string())],
                "{kind:?}"
            );
            assert_eq!(
                to_ops(&dir, &event(kind, dir.join("sub").join("b.ts"))),
                vec![Op::Push("sub/b.ts".to_string(), "content-b".to_string())],
                "{kind:?}"
            );
        }
        Ok(())
    }

    #[test]
    fn test_to_ops_delete() -> ::anyhow::Result<()> {
        let (_temp_dir, dir) = canonical_temp_dir()?;
        for kind in [
            ::notify::EventKind::Remove(::notify::event::RemoveKind::File),
            ::notify::EventKind::Modify(::notify::event::ModifyKind::Name(
                ::notify::event::RenameMode::From,
            )),
        ] {
            // The file no longer exists when these events are received.
            assert_eq!(
                to_ops(&dir, &event(kind, dir.join("sub").join("a.js"))),
                vec![Op::Delete("sub/a.js".to_string())],
                "{kind:?}"
            );
        }
        Ok(())
    }

    #[test]
    fn test_to_ops_multiple_paths() -> ::anyhow::Result<()> {
        let (_temp_dir, dir) = canonical_temp_dir()?;
        let event = ::notify::Event::new(::notify::EventKind::Remove(
            ::notify::event::RemoveKind::File,
        ))
        .add_path(dir.join("a.js"))
        .add_path(dir.join("b.md"))
        .add_path(dir.join("c.txt"));
        assert_eq!(
            to_ops(&dir, &event),
            vec![
                Op::Delete("a.js".to_string()),
                Op::Delete("c.txt".to_string())
            ]
        );
        Ok(())
    }

    #[test]
    fn test_to_ops_skips_non_sync_target_extensions() -> ::anyhow::Result<()> {
        let (_temp_dir, dir) = canonical_temp_dir()?;
        std::fs::write(dir.join("a.md"), "content")?;
        for kind in [
            ::notify::EventKind::Create(::notify::event::CreateKind::File),
            ::notify::EventKind::Modify(::notify::event::ModifyKind::Data(
                ::notify::event::DataChange::Any,
            )),
            ::notify::EventKind::Remove(::notify::event::RemoveKind::File),
        ] {
            assert_eq!(
                to_ops(&dir, &event(kind, dir.join("a.md"))),
                vec![],
                "{kind:?}"
            );
        }
        Ok(())
    }

    #[test]
    fn test_to_ops_skips_unreadable_files() -> ::anyhow::Result<()> {
        let (_temp_dir, dir) = canonical_temp_dir()?;
        // Removed before the event is handled.
        let kind = ::notify::EventKind::Create(::notify::event::CreateKind::File);
        assert_eq!(to_ops(&dir, &event(kind, dir.join("a.js"))), vec![]);
        // Not valid UTF-8.
        std::fs::write(dir.join("b.js"), [0xff, 0xfe])?;
        assert_eq!(to_ops(&dir, &event(kind, dir.join("b.js"))), vec![]);
        Ok(())
    }

    #[test]
    fn test_to_ops_ignored_kinds() -> ::anyhow::Result<()> {
        let (_temp_dir, dir) = canonical_temp_dir()?;
        std::fs::write(dir.join("a.js"), "content")?;
        for kind in [
            ::notify::EventKind::Any,
            ::notify::EventKind::Other,
            ::notify::EventKind::Access(::notify::event::AccessKind::Any),
            ::notify::EventKind::Create(::notify::event::CreateKind::Any),
            ::notify::EventKind::Create(::notify::event::CreateKind::Folder),
            ::notify::EventKind::Create(::notify::event::CreateKind::Other),
            ::notify::EventKind::Modify(::notify::event::ModifyKind::Any),
            ::notify::EventKind::Modify(::notify::event::ModifyKind::Other),
            ::notify::EventKind::Modify(::notify::event::ModifyKind::Metadata(
                ::notify::event::MetadataKind::Any,
            )),
            ::notify::EventKind::Modify(::notify::event::ModifyKind::Name(
                ::notify::event::RenameMode::Any,
            )),
            ::notify::EventKind::Modify(::notify::event::ModifyKind::Name(
                ::notify::event::RenameMode::Both,
            )),
            ::notify::EventKind::Modify(::notify::event::ModifyKind::Name(
                ::notify::event::RenameMode::Other,
            )),
            ::notify::EventKind::Remove(::notify::event::RemoveKind::Any),
            ::notify::EventKind::Remove(::notify::event::RemoveKind::Folder),
            ::notify::EventKind::Remove(::notify::event::RemoveKind::Other),
        ] {
            assert_eq!(
                to_ops(&dir, &event(kind, dir.join("a.js"))),
                vec![],
                "{kind:?}"
            );
        }
        Ok(())
    }

    #[test]
    fn test_diff() {
        let files = |entries: &[(&str, &str)]| {
            entries
                .iter()
                .map(|(filename, content)| (filename.to_string(), content.to_string()))
                .collect::<BTreeMap<String, String>>()
        };
        let local = files(&[
            ("b.js", "b"),
            ("c.js", "c-local"),
            ("d.js", "d"),
            ("a.js", "a"),
        ]);
        let remote = files(&[
            ("c.js", "c-remote"),
            ("d.js", "d"),
            ("f.js", "f"),
            ("e.js", "e"),
        ]);
        assert_eq!(
            diff(&local, &remote),
            Diff {
                differ: vec!["c.js".to_string()],
                local_only: vec!["a.js".to_string(), "b.js".to_string()],
                remote_only: vec!["e.js".to_string(), "f.js".to_string()],
            }
        );
        assert_eq!(
            diff(&local, &local),
            Diff {
                differ: vec![],
                local_only: vec![],
                remote_only: vec![],
            }
        );
    }

    #[tokio::test]
    async fn test_fetch_diff() -> ::anyhow::Result<()> {
        use self::api_client::test_support::*;
        let (_temp_dir, dir) = canonical_temp_dir()?;
        std::fs::write(dir.join("a.js"), "a")?;
        std::fs::write(dir.join("b.js"), "b-local")?;
        let (client, mut server_rx, server_tx) = connect();
        let (diff, request) = ::tokio::try_join!(
            async {
                fetch_diff(&dir, &client)
                    .await
                    .map_err(|e| ::anyhow::anyhow!(e))
            },
            async {
                let request = recv_request(&mut server_rx).await?;
                send_response(
                    &server_tx,
                    ::serde_json::json!({
                        "jsonrpc": "2.0",
                        "id": request["id"],
                        "result": [
                            {"filename": "b.js", "content": "b-remote"},
                            {"filename": "c.js", "content": "c"},
                        ],
                    }),
                )?;
                ::anyhow::Ok(request)
            }
        )?;
        assert_eq!(request["method"], "getAllFiles");
        assert_eq!(request["params"], ::serde_json::json!({"server": "home"}));
        assert_eq!(
            diff,
            Diff {
                differ: vec!["b.js".to_string()],
                local_only: vec!["a.js".to_string()],
                remote_only: vec!["c.js".to_string()],
            }
        );
        Ok(())
    }

    #[test]
    fn test_to_local_path() {
        let dir = std::path::Path::new("/dir");
        assert_eq!(to_local_path(dir, "a.js"), Some(dir.join("a.js")));
        assert_eq!(
            to_local_path(dir, "sub/b.ts"),
            Some(dir.join("sub").join("b.ts"))
        );
        for filename in [
            "",
            "a.md",
            "../a.js",
            "sub/../../a.js",
            "/a.js",
            "./a.js",
            "sub/..",
        ] {
            assert_eq!(to_local_path(dir, filename), None, "{filename:?}");
        }
    }

    #[tokio::test]
    async fn test_download() -> ::anyhow::Result<()> {
        use self::api_client::test_support::*;
        let (_temp_dir, temp_dir) = canonical_temp_dir()?;
        // Nested so that writing outside `dir` can be detected.
        let dir = temp_dir.join("dir");
        std::fs::create_dir_all(&dir)?;
        std::fs::write(dir.join("a.js"), "a")?;
        std::fs::write(dir.join("b.js"), "b-local")?;
        std::fs::write(dir.join("c.js"), "c")?;
        let (client, mut server_rx, server_tx) = connect();
        let ((), request) = ::tokio::try_join!(
            async {
                let result = download(&dir, &client).await;
                // Close the connection so that the server notices that no more requests come.
                drop(client);
                result.map_err(|e| ::anyhow::anyhow!(e))
            },
            async {
                let request = recv_request(&mut server_rx).await?;
                send_response(
                    &server_tx,
                    ::serde_json::json!({
                        "jsonrpc": "2.0",
                        "id": request["id"],
                        "result": [
                            {"filename": "../f.js", "content": "f"},
                            {"filename": "b.js", "content": "b-remote"},
                            {"filename": "c.js", "content": "c"},
                            {"filename": "d.js", "content": "d"},
                            {"filename": "sub/e.js", "content": "e"},
                        ],
                    }),
                )?;
                ::anyhow::Ok(request)
            }
        )?;
        assert_eq!(request["method"], "getAllFiles");
        // No more requests.
        assert!(server_rx.recv().await.is_none());
        let mut files = read_dir_recursive(&temp_dir)?;
        // `read_dir` does not guarantee any order.
        files.sort();
        assert_eq!(
            files,
            vec![
                ("dir/a.js".to_string(), "a".to_string()),
                ("dir/b.js".to_string(), "b-remote".to_string()),
                ("dir/c.js".to_string(), "c".to_string()),
                ("dir/d.js".to_string(), "d".to_string()),
                ("dir/sub/e.js".to_string(), "e".to_string()),
            ]
        );
        Ok(())
    }

    #[tokio::test]
    async fn test_upload() -> ::anyhow::Result<()> {
        use self::api_client::test_support::*;
        let (_temp_dir, dir) = canonical_temp_dir()?;
        std::fs::write(dir.join("a.js"), "a")?;
        std::fs::write(dir.join("b.js"), "b-local")?;
        std::fs::write(dir.join("c.js"), "c")?;
        let (client, mut server_rx, server_tx) = connect();
        let ((), requests) = ::tokio::try_join!(
            async {
                let result = upload(&dir, &client).await;
                // Close the connection so that the server notices that no more requests come.
                drop(client);
                result.map_err(|e| ::anyhow::anyhow!(e))
            },
            async {
                let mut requests = vec![];
                let request = recv_request(&mut server_rx).await?;
                send_response(
                    &server_tx,
                    ::serde_json::json!({
                        "jsonrpc": "2.0",
                        "id": request["id"],
                        "result": [
                            {"filename": "b.js", "content": "b-remote"},
                            {"filename": "c.js", "content": "c"},
                            {"filename": "d.js", "content": "d"},
                        ],
                    }),
                )?;
                requests.push(request);
                for _ in 0..2 {
                    let request = recv_request(&mut server_rx).await?;
                    send_response(
                        &server_tx,
                        ::serde_json::json!({"jsonrpc": "2.0", "id": request["id"], "result": "OK"}),
                    )?;
                    requests.push(request);
                }
                ::anyhow::Ok(requests)
            }
        )?;
        assert_eq!(
            requests
                .iter()
                .map(|it| (it["method"].clone(), it["params"].clone()))
                .collect::<Vec<_>>(),
            vec![
                (
                    ::serde_json::json!("getAllFiles"),
                    ::serde_json::json!({"server": "home"})
                ),
                (
                    ::serde_json::json!("pushFile"),
                    ::serde_json::json!({"filename": "a.js", "content": "a", "server": "home"})
                ),
                (
                    ::serde_json::json!("pushFile"),
                    ::serde_json::json!({"filename": "b.js", "content": "b-local", "server": "home"})
                ),
            ]
        );
        // No more requests (e.g. deleting "d.js").
        assert!(server_rx.recv().await.is_none());
        Ok(())
    }

    #[tokio::test]
    async fn test_watch_loop_shows_diff_when_connected() -> ::anyhow::Result<()> {
        use self::api_client::test_support::*;
        let (_temp_dir, dir) = canonical_temp_dir()?;
        let (client, mut server_rx, server_tx) = connect();
        let (_tx, rx) = ::tokio::sync::broadcast::channel(1);
        let (client_tx, client_rx) = ::tokio::sync::watch::channel(None);
        let (command_tx, command_rx) = ::tokio::sync::mpsc::channel(1);
        let handle = ::tokio::spawn(watch_loop(dir, rx, client_rx, command_rx, false));
        client_tx.send(Some(std::sync::Arc::new(client)))?;
        // Time out so that the test fails instead of hanging if no request comes.
        let request = ::tokio::time::timeout(
            std::time::Duration::from_secs(5),
            recv_request(&mut server_rx),
        )
        .await??;
        assert_eq!(request["method"], "getAllFiles");
        send_response(
            &server_tx,
            ::serde_json::json!({"jsonrpc": "2.0", "id": request["id"], "result": []}),
        )?;
        drop(command_tx);
        handle.await?;
        // No more requests.
        drop(client_tx);
        assert!(server_rx.recv().await.is_none());
        Ok(())
    }

    /// Runs `watch_loop` connected to an in-memory server, sends `command`, and stops it.
    ///
    /// Returns the requests the server received. Requests to `getAllFiles` are answered with no files.
    async fn run_watch_loop_with_command(
        command: Command,
    ) -> ::anyhow::Result<Vec<::serde_json::Value>> {
        use self::api_client::test_support::*;
        let (_temp_dir, dir) = canonical_temp_dir()?;
        let (client, mut server_rx, server_tx) = connect();
        let (_tx, rx) = ::tokio::sync::broadcast::channel(1);
        let (client_tx, client_rx) =
            ::tokio::sync::watch::channel(Some(std::sync::Arc::new(client)));
        let (command_tx, command_rx) = ::tokio::sync::mpsc::channel(1);
        let handle = ::tokio::spawn(watch_loop(dir, rx, client_rx, command_rx, false));
        command_tx.send(command).await?;
        // `watch_loop` stops after handling `command`, and then the client is dropped.
        drop(command_tx);
        drop(client_tx);
        let mut requests = vec![];
        while let Some(message) = server_rx.recv().await {
            let request: ::serde_json::Value = match message {
                ::axum::extract::ws::Message::Text(text) => ::serde_json::from_str(text.as_str())?,
                message @ (::axum::extract::ws::Message::Binary(_)
                | ::axum::extract::ws::Message::Ping(_)
                | ::axum::extract::ws::Message::Pong(_)
                | ::axum::extract::ws::Message::Close(_)) => {
                    ::anyhow::bail!("unexpected message: {message:?}")
                }
            };
            send_response(
                &server_tx,
                ::serde_json::json!({"jsonrpc": "2.0", "id": request["id"], "result": []}),
            )?;
            requests.push(request);
        }
        handle.await?;
        Ok(requests)
    }

    #[tokio::test]
    async fn test_watch_loop_shows_diff_when_auto_push_turned_on() -> ::anyhow::Result<()> {
        let requests = run_watch_loop_with_command(Command::SetAutoPush(true)).await?;
        assert_eq!(requests.len(), 1);
        assert_eq!(requests[0]["method"], "getAllFiles");
        Ok(())
    }

    #[test]
    fn test_parse_command() {
        assert_eq!(parse_command("download"), Some(Command::Download));
        assert_eq!(parse_command("upload"), Some(Command::Upload));
        assert_eq!(
            parse_command("auto-push on"),
            Some(Command::SetAutoPush(true))
        );
        assert_eq!(
            parse_command("auto-push off"),
            Some(Command::SetAutoPush(false))
        );
        assert_eq!(parse_command(" upload \n"), Some(Command::Upload));
        for line in ["", "unknown", "Upload", "auto-push", "auto-push  on"] {
            assert_eq!(parse_command(line), None, "{line:?}");
        }
    }

    #[tokio::test]
    async fn test_watch_loop_download() -> ::anyhow::Result<()> {
        // The details of downloading are tested in `test_download`.
        let requests = run_watch_loop_with_command(Command::Download).await?;
        assert_eq!(requests.len(), 1);
        assert_eq!(requests[0]["method"], "getAllFiles");
        Ok(())
    }

    #[tokio::test]
    async fn test_watch_loop_upload() -> ::anyhow::Result<()> {
        // The details of uploading are tested in `test_upload`.
        let requests = run_watch_loop_with_command(Command::Upload).await?;
        assert_eq!(requests.len(), 1);
        assert_eq!(requests[0]["method"], "getAllFiles");
        Ok(())
    }

    #[tokio::test]
    async fn test_watch_loop_does_not_show_diff_when_auto_push_turned_off() -> ::anyhow::Result<()>
    {
        let requests = run_watch_loop_with_command(Command::SetAutoPush(false)).await?;
        assert_eq!(requests, Vec::<::serde_json::Value>::new());
        Ok(())
    }

    #[test]
    fn test_app_state() {
        fn assert_impls<T: Clone + Send + Sync>() {}
        assert_impls::<AppState>();
    }
}
