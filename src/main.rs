mod api_client;

use self::api_client::Api as _;
use self::api_client::ApiClient;
use self::api_client::CalculateRam;
use self::api_client::DeleteFile;
use self::api_client::GetAllFileMetadata;
use self::api_client::GetAllFiles;
use self::api_client::GetAllServers;
use self::api_client::GetDefinitionFile;
use self::api_client::GetFile;
use self::api_client::GetFileMetadata;
use self::api_client::GetFileNames;
use self::api_client::GetSaveFile;
use self::api_client::PushFile;

async fn handler(
    ws: ::axum::extract::ws::WebSocketUpgrade,
) -> ::axum::response::Response<::axum::body::Body> {
    ws.on_upgrade(handle_socket)
}

async fn handle_socket(socket: ::axum::extract::ws::WebSocket) {
    let mut client = ApiClient::new(socket);

    match client.call(GetAllServers).await {
        Err(e) => println!("Error {:?}", e),
        Ok(x) => {
            println!("GetAllServers result: {:#?}", x);
        }
    }

    match client
        .call(GetAllFiles {
            server: "home".to_string(),
        })
        .await
    {
        Err(e) => println!("Error {:?}", e),
        Ok(x) => {
            println!("GetAllFiles result: {:#?}", x);
        }
    }

    match client
        .call(GetAllFileMetadata {
            server: "home".to_string(),
        })
        .await
    {
        Err(e) => println!("Error {:?}", e),
        Ok(x) => {
            println!("GetAllFileMetadata result: {:#?}", x);
        }
    }

    match client.call(GetSaveFile).await {
        Err(e) => println!("Error {:?}", e),
        Ok(x) => {
            println!("GetSaveFile result: {:#?}", x);
        }
    }

    match client.call(GetDefinitionFile).await {
        Err(e) => println!("Error {:?}", e),
        Ok(x) => {
            println!("GetDefinitionFile result: {:#?}", x);
        }
    }

    match client
        .call(GetFileNames {
            server: "home".to_string(),
        })
        .await
    {
        Err(e) => println!("Error {:?}", e),
        Ok(x) => {
            println!("GetFileNames result: {:#?}", x);
        }
    }

    match client
        .call(PushFile {
            server: "home".to_string(),
            filename: "xxx.js".to_string(),
            content: "console.log('Hello, world!');".to_string(),
        })
        .await
    {
        Err(e) => println!("Error {:?}", e),
        Ok(x) => {
            println!("PushFile result: {:#?}", x);
        }
    }

    match client
        .call(GetFile {
            server: "home".to_string(),
            filename: "xxx.js".to_string(),
        })
        .await
    {
        Err(e) => println!("Error {:?}", e),
        Ok(x) => {
            println!("GetFile result: {:#?}", x);
        }
    }

    match client
        .call(GetFileMetadata {
            server: "home".to_string(),
            filename: "xxx.js".to_string(),
        })
        .await
    {
        Err(e) => println!("Error {:?}", e),
        Ok(x) => {
            println!("GetFileMetadata result: {:#?}", x);
        }
    }

    match client
        .call(CalculateRam {
            server: "home".to_string(),
            filename: "xxx.js".to_string(),
        })
        .await
    {
        Err(e) => println!("Error {:?}", e),
        Ok(x) => {
            println!("CalculateRam result: {:#?}", x);
        }
    }

    match client
        .call(DeleteFile {
            server: "home".to_string(),
            filename: "xxx.js".to_string(),
        })
        .await
    {
        Err(e) => println!("Error {:?}", e),
        Ok(x) => {
            println!("DeleteFile result: {:#?}", x);
        }
    }
}

fn router() -> ::axum::Router {
    ::axum::Router::new().route("/", ::axum::routing::any(handler))
}

#[::tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let router = router();
    let addr = "0.0.0.0:3000";
    let listener = ::tokio::net::TcpListener::bind(addr).await?;
    ::axum::serve(listener, router).await?;
    Ok(())
}
