#[derive(Clone, Debug, ::serde::Serialize)]
#[serde(rename_all = "camelCase")]
#[serde(tag = "method", content = "params")]
pub enum Request {
    /// Create or update a file.
    PushFile(PushFile),
    /// Read a file and its content.
    GetFile(GetFile),
    /// Read metadata of a file.
    GetFileMetadata(GetFileMetadata),
    /// Delete a file.
    DeleteFile(DeleteFile),
    /// List all file names on a server.
    GetFileNames(GetFileNames),
    /// Get the content of all files on a server.
    GetAllFiles(GetAllFiles),
    /// Read metadata of all files on a server.
    GetAllFileMetadata(GetAllFileMetadata),
    /// Calculate the in-game ram cost of a script.
    CalculateRam(CalculateRam),
    /// Get the definition file of NS APIs.
    GetDefinitionFile(GetDefinitionFile),
    /// Get save data.
    GetSaveFile(GetSaveFile),
    /// Get all servers.
    GetAllServers(GetAllServers),
}

#[derive(Clone, Debug, ::serde::Serialize)]
pub struct PushFile {
    pub filename: String,
    pub content: String,
    pub server: String,
}

impl From<PushFile> for Request {
    fn from(request: PushFile) -> Self {
        Request::PushFile(request)
    }
}

#[derive(Clone, Debug, ::serde::Deserialize)]
pub struct PushFileResult(pub String);

impl Api<PushFile> for ApiClient {
    type Response = PushFileResult;

    async fn call(
        &self,
        request: PushFile,
    ) -> Result<Self::Response, Box<dyn std::error::Error + Send + Sync>> {
        self.call_impl(request).await
    }
}

#[derive(Clone, Debug, ::serde::Serialize)]
pub struct GetFile {
    pub filename: String,
    pub server: String,
}

impl From<GetFile> for Request {
    fn from(request: GetFile) -> Self {
        Request::GetFile(request)
    }
}

#[derive(Clone, Debug, ::serde::Deserialize)]
pub struct GetFileResult(pub String);

impl Api<GetFile> for ApiClient {
    type Response = GetFileResult;

    async fn call(
        &self,
        request: GetFile,
    ) -> Result<Self::Response, Box<dyn std::error::Error + Send + Sync>> {
        self.call_impl(request).await
    }
}

#[derive(Clone, Debug, ::serde::Serialize)]
pub struct GetFileMetadata {
    pub filename: String,
    pub server: String,
}

impl From<GetFileMetadata> for Request {
    fn from(request: GetFileMetadata) -> Self {
        Request::GetFileMetadata(request)
    }
}

#[derive(Clone, Debug, ::serde::Deserialize)]
pub struct GetFileMetadataResult {
    pub filename: String,
    pub atime: i64,
    pub btime: i64,
    pub mtime: i64,
}

impl Api<GetFileMetadata> for ApiClient {
    type Response = GetFileMetadataResult;

    async fn call(
        &self,
        request: GetFileMetadata,
    ) -> Result<Self::Response, Box<dyn std::error::Error + Send + Sync>> {
        self.call_impl(request).await
    }
}

#[derive(Clone, Debug, ::serde::Serialize)]
pub struct DeleteFile {
    pub filename: String,
    pub server: String,
}

impl From<DeleteFile> for Request {
    fn from(request: DeleteFile) -> Self {
        Request::DeleteFile(request)
    }
}

#[derive(Clone, Debug, ::serde::Deserialize)]
pub struct DeleteFileResult(pub String);

impl Api<DeleteFile> for ApiClient {
    type Response = DeleteFileResult;

    async fn call(
        &self,
        request: DeleteFile,
    ) -> Result<Self::Response, Box<dyn std::error::Error + Send + Sync>> {
        self.call_impl(request).await
    }
}

#[derive(Clone, Debug, ::serde::Serialize)]
pub struct GetFileNames {
    pub server: String,
}

impl From<GetFileNames> for Request {
    fn from(request: GetFileNames) -> Self {
        Request::GetFileNames(request)
    }
}

#[derive(Clone, Debug, ::serde::Deserialize)]
pub struct GetFileNamesResult(pub Vec<String>);

#[derive(Clone, Debug, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GetFileNamesResultItem {
    pub filename: String,
}

impl Api<GetFileNames> for ApiClient {
    type Response = GetFileNamesResult;

    async fn call(
        &self,
        request: GetFileNames,
    ) -> Result<Self::Response, Box<dyn std::error::Error + Send + Sync>> {
        self.call_impl(request).await
    }
}

#[derive(Clone, Debug, ::serde::Serialize)]
pub struct GetAllFiles {
    pub server: String,
}

impl From<GetAllFiles> for Request {
    fn from(request: GetAllFiles) -> Self {
        Request::GetAllFiles(request)
    }
}

#[derive(Debug, ::serde::Deserialize)]
pub struct GetAllFilesResult(pub Vec<GetAllFilesResultItem>);

#[derive(Clone, Debug, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GetAllFilesResultItem {
    pub filename: String,
    pub content: String,
}

impl Api<GetAllFiles> for ApiClient {
    type Response = GetAllFilesResult;

    async fn call(
        &self,
        request: GetAllFiles,
    ) -> Result<Self::Response, Box<dyn std::error::Error + Send + Sync>> {
        self.call_impl(request).await
    }
}

#[derive(Clone, Debug, ::serde::Serialize)]
pub struct GetAllFileMetadata {
    pub server: String,
}

impl From<GetAllFileMetadata> for Request {
    fn from(request: GetAllFileMetadata) -> Self {
        Request::GetAllFileMetadata(request)
    }
}

#[derive(Clone, Debug, ::serde::Deserialize)]
pub struct GetAllFileMetadataResult(pub Vec<GetAllFileMetadataResultItem>);

#[derive(Clone, Debug, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GetAllFileMetadataResultItem {
    pub filename: String,
    pub atime: i64,
    pub btime: i64,
    pub mtime: i64,
}

impl Api<GetAllFileMetadata> for ApiClient {
    type Response = GetAllFileMetadataResult;

    async fn call(
        &self,
        request: GetAllFileMetadata,
    ) -> Result<Self::Response, Box<dyn std::error::Error + Send + Sync>> {
        self.call_impl(request).await
    }
}

#[derive(Clone, Debug, ::serde::Serialize)]
pub struct CalculateRam {
    pub filename: String,
    pub server: String,
}

impl From<CalculateRam> for Request {
    fn from(request: CalculateRam) -> Self {
        Request::CalculateRam(request)
    }
}

#[derive(Clone, Debug, ::serde::Deserialize)]
pub struct CalculateRamResult(pub f64);

impl Api<CalculateRam> for ApiClient {
    type Response = CalculateRamResult;

    async fn call(
        &self,
        request: CalculateRam,
    ) -> Result<Self::Response, Box<dyn std::error::Error + Send + Sync>> {
        self.call_impl(request).await
    }
}

#[derive(Clone, Debug, ::serde::Serialize)]
pub struct GetDefinitionFile;

impl From<GetDefinitionFile> for Request {
    fn from(request: GetDefinitionFile) -> Self {
        Request::GetDefinitionFile(request)
    }
}

#[derive(Clone, Debug, ::serde::Deserialize)]
pub struct GetDefinitionFileResult(pub String);

impl Api<GetDefinitionFile> for ApiClient {
    type Response = GetDefinitionFileResult;

    async fn call(
        &self,
        request: GetDefinitionFile,
    ) -> Result<Self::Response, Box<dyn std::error::Error + Send + Sync>> {
        self.call_impl(request).await
    }
}

#[derive(Clone, Debug, ::serde::Serialize)]
pub struct GetSaveFile;

impl From<GetSaveFile> for Request {
    fn from(request: GetSaveFile) -> Self {
        Request::GetSaveFile(request)
    }
}

#[derive(Clone, Debug, ::serde::Deserialize)]
pub struct GetSaveFileResult {
    pub identifier: String,
    pub binary: bool,
    pub save: String,
}

impl Api<GetSaveFile> for ApiClient {
    type Response = GetSaveFileResult;

    async fn call(
        &self,
        request: GetSaveFile,
    ) -> Result<Self::Response, Box<dyn std::error::Error + Send + Sync>> {
        self.call_impl(request).await
    }
}

#[derive(Clone, Debug, ::serde::Serialize)]
pub struct GetAllServers;

impl From<GetAllServers> for Request {
    fn from(request: GetAllServers) -> Self {
        Request::GetAllServers(request)
    }
}

#[derive(Clone, Debug, ::serde::Deserialize)]
pub struct GetAllServersResult(pub Vec<GetAllServersResultItem>);

#[derive(Clone, Debug, ::serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GetAllServersResultItem {
    pub hostname: String,
    pub has_admin_rights: bool,
    pub purchased_by_player: bool,
}

impl Api<GetAllServers> for ApiClient {
    type Response = GetAllServersResult;

    async fn call(
        &self,
        request: GetAllServers,
    ) -> Result<Self::Response, Box<dyn std::error::Error + Send + Sync>> {
        self.call_impl(request).await
    }
}

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, ::serde::Deserialize, ::serde::Serialize)]
struct Id(u32);

const JSON_RPC_VERSION: &str = "2.0";

/// <https://www.jsonrpc.org/specification>
#[derive(::serde::Serialize)]
struct JsonRpcRequest {
    jsonrpc: String,
    id: Id,
    #[serde(flatten)]
    method_and_params: Request,
}

#[derive(::serde::Deserialize)]
struct JsonRpcResponse {
    jsonrpc: String,
    id: Id,
    result: Option<::serde_json::Value>,
    error: Option<JsonRpcResponseError>,
}

impl JsonRpcResponse {
    fn into_result(self) -> Result<::serde_json::Value, CallError> {
        if self.jsonrpc != JSON_RPC_VERSION {
            return Err(CallError::InvalidJsonRpcVersion);
        }
        match (self.result, self.error) {
            (Some(result), None) => Ok(result),
            (None, Some(e)) => Err(CallError::JsonRpcErrorResponse(e)),
            (None, None) | (Some(_), Some(_)) => Err(CallError::InvalidJsonRpcResponse),
        }
    }
}

#[derive(Debug, ::serde::Deserialize)]
struct JsonRpcResponseError {
    code: i32,
    message: String,
    data: Option<::serde_json::Value>,
}

pub struct ApiClient {
    next_id: std::sync::atomic::AtomicU32,
    /// In-flight requests keyed by id. `None` means the connection is closed.
    pending: std::sync::Arc<
        std::sync::Mutex<
            Option<
                std::collections::HashMap<
                    Id,
                    ::tokio::sync::oneshot::Sender<Result<::serde_json::Value, CallError>>,
                >,
            >,
        >,
    >,
    sink: ::tokio::sync::Mutex<
        std::pin::Pin<
            Box<
                dyn ::futures_util::Sink<::axum::extract::ws::Message, Error = ::axum::Error>
                    + Send,
            >,
        >,
    >,
    closed: ::tokio::sync::watch::Receiver<bool>,
    reader: ::tokio::task::JoinHandle<()>,
}

impl ApiClient {
    pub fn new(socket: ::axum::extract::ws::WebSocket) -> Self {
        use ::futures_util::StreamExt as _;
        let (sink, stream) = socket.split();
        Self::from_parts(sink, stream)
    }

    fn from_parts<Si, St>(sink: Si, stream: St) -> Self
    where
        Si: ::futures_util::Sink<::axum::extract::ws::Message, Error = ::axum::Error>
            + Send
            + 'static,
        St: ::futures_util::Stream<Item = Result<::axum::extract::ws::Message, ::axum::Error>>
            + Send
            + Unpin
            + 'static,
    {
        let pending = std::sync::Arc::new(std::sync::Mutex::new(Some(
            std::collections::HashMap::new(),
        )));
        let (closed_tx, closed_rx) = ::tokio::sync::watch::channel(false);
        let reader = ::tokio::spawn(read_loop(stream, pending.clone(), closed_tx));
        Self {
            next_id: std::sync::atomic::AtomicU32::new(1),
            pending,
            sink: ::tokio::sync::Mutex::new(Box::pin(sink)),
            closed: closed_rx,
            reader,
        }
    }

    /// Completes when the connection is closed.
    ///
    /// Cancel-safe.
    pub async fn closed(&self) {
        let mut closed = self.closed.clone();
        // An error means the sender (reader task) is gone, which also means closed.
        let _ = closed.wait_for(|closed| *closed).await;
    }

    async fn call_impl<T: Into<Request>, U: ::serde::de::DeserializeOwned>(
        &self,
        request: T,
    ) -> Result<U, Box<dyn std::error::Error + Send + Sync>> {
        use ::futures_util::SinkExt as _;

        let id = Id(self
            .next_id
            .fetch_add(1, std::sync::atomic::Ordering::Relaxed));
        let message = ::serde_json::to_string(&JsonRpcRequest {
            jsonrpc: JSON_RPC_VERSION.to_owned(),
            id,
            method_and_params: request.into(),
        })
        .map_err(CallError::Serialize)?;

        // Register the return envelope before sending, so that a fast response is not missed.
        let (tx, rx) = ::tokio::sync::oneshot::channel();
        match self.pending.lock().expect("pending lock").as_mut() {
            None => return Err(CallError::Disconnected)?,
            Some(pending) => {
                pending.insert(id, tx);
            }
        }

        let send_result = self
            .sink
            .lock()
            .await
            .send(::axum::extract::ws::Message::Text(message.into()))
            .await;
        match send_result {
            Ok(()) => {
                // do nothing
            }
            Err(e) => {
                match self.pending.lock().expect("pending lock").as_mut() {
                    None => {
                        // do nothing (already closed; the sender has been dropped)
                    }
                    Some(pending) => {
                        pending.remove(&id);
                    }
                }
                return Err(CallError::SocketSend(e))?;
            }
        }

        // The sender is dropped without sending when the connection is closed.
        let result = rx.await.map_err(|_| CallError::Disconnected)??;
        let result = ::serde_json::from_value::<U>(result).map_err(CallError::DeserializeResult)?;
        Ok(result)
    }
}

impl Drop for ApiClient {
    fn drop(&mut self) {
        self.reader.abort();
    }
}

/// Reads messages from the socket and delivers each response to the caller waiting for its id.
async fn read_loop<St>(
    mut stream: St,
    pending: std::sync::Arc<
        std::sync::Mutex<
            Option<
                std::collections::HashMap<
                    Id,
                    ::tokio::sync::oneshot::Sender<Result<::serde_json::Value, CallError>>,
                >,
            >,
        >,
    >,
    closed: ::tokio::sync::watch::Sender<bool>,
) where
    St: ::futures_util::Stream<Item = Result<::axum::extract::ws::Message, ::axum::Error>> + Unpin,
{
    use ::futures_util::StreamExt as _;

    while let Some(message_result) = stream.next().await {
        let text = match message_result {
            Err(e) => {
                eprintln!("socket receive error: {}", e);
                break;
            }
            Ok(::axum::extract::ws::Message::Close(_)) => break,
            Ok(::axum::extract::ws::Message::Ping(_) | ::axum::extract::ws::Message::Pong(_)) => {
                continue;
            }
            Ok(::axum::extract::ws::Message::Text(text)) => text,
            Ok(message @ ::axum::extract::ws::Message::Binary(_)) => {
                eprintln!("unexpected message: {:?}", message);
                continue;
            }
        };

        let response = match ::serde_json::from_str::<JsonRpcResponse>(text.as_str()) {
            Ok(response) => response,
            Err(e) => {
                eprintln!("invalid json rpc response: {} ({:?})", e, text.as_str());
                continue;
            }
        };

        let sender = pending
            .lock()
            .expect("pending lock")
            .as_mut()
            .and_then(|pending| pending.remove(&response.id));
        match sender {
            None => eprintln!("response for unknown id: {:?}", response.id),
            Some(sender) => {
                // An error means the caller is gone (cancelled). Nothing to do.
                let _ = sender.send(response.into_result());
            }
        }
    }

    // Dropping all senders wakes up every waiting caller with `Disconnected`.
    pending.lock().expect("pending lock").take();
    let _ = closed.send(true);
}

#[derive(Debug, ::thiserror::Error)]
enum CallError {
    #[error("deserialize result: {0}")]
    DeserializeResult(::serde_json::Error),
    #[error("disconnected")]
    Disconnected,
    #[error("invalid json rpc response")]
    InvalidJsonRpcResponse,
    #[error("invalid json rpc version")]
    InvalidJsonRpcVersion,
    #[error("json rpc error response: {0:?}")]
    JsonRpcErrorResponse(JsonRpcResponseError),
    #[error("serialize: {0}")]
    Serialize(::serde_json::Error),
    #[error("socket send: {0}")]
    SocketSend(::axum::Error),
}

pub trait Api<R: Into<Request>> {
    type Response;

    async fn call(
        &self,
        request: R,
    ) -> Result<Self::Response, Box<dyn std::error::Error + Send + Sync>>;
}

/// An in-memory server for testing code that uses `ApiClient`.
#[cfg(test)]
pub(crate) mod test_support {
    use super::*;

    pub(crate) type ServerRx = ::tokio::sync::mpsc::UnboundedReceiver<::axum::extract::ws::Message>;
    pub(crate) type ServerTx =
        ::tokio::sync::mpsc::UnboundedSender<Result<::axum::extract::ws::Message, ::axum::Error>>;

    /// Returns a client connected to an in-memory server.
    ///
    /// The server receives requests from `ServerRx` and sends responses with `ServerTx`.
    /// Dropping `ServerTx` closes the connection.
    pub(crate) fn connect() -> (ApiClient, ServerRx, ServerTx) {
        let (sink_tx, sink_rx) = ::tokio::sync::mpsc::unbounded_channel();
        let (stream_tx, stream_rx) = ::tokio::sync::mpsc::unbounded_channel();
        let sink = ::futures_util::sink::unfold(
            sink_tx,
            |sink_tx: ::tokio::sync::mpsc::UnboundedSender<::axum::extract::ws::Message>,
             message| async move {
                sink_tx.send(message).map_err(::axum::Error::new)?;
                Ok::<_, ::axum::Error>(sink_tx)
            },
        );
        let stream = Box::pin(::futures_util::stream::unfold(
            stream_rx,
            |mut stream_rx| async move { stream_rx.recv().await.map(|it| (it, stream_rx)) },
        ));
        (ApiClient::from_parts(sink, stream), sink_rx, stream_tx)
    }

    pub(crate) async fn recv_request(
        server_rx: &mut ServerRx,
    ) -> ::anyhow::Result<::serde_json::Value> {
        match server_rx.recv().await {
            None => ::anyhow::bail!("client sink closed"),
            Some(::axum::extract::ws::Message::Text(text)) => {
                Ok(::serde_json::from_str(text.as_str())?)
            }
            Some(
                message @ (::axum::extract::ws::Message::Binary(_)
                | ::axum::extract::ws::Message::Ping(_)
                | ::axum::extract::ws::Message::Pong(_)
                | ::axum::extract::ws::Message::Close(_)),
            ) => ::anyhow::bail!("unexpected message: {message:?}"),
        }
    }

    pub(crate) fn send_message(
        server_tx: &ServerTx,
        message: ::axum::extract::ws::Message,
    ) -> ::anyhow::Result<()> {
        server_tx
            .send(Ok(message))
            .map_err(|_| ::anyhow::anyhow!("client stream closed"))
    }

    pub(crate) fn send_response(
        server_tx: &ServerTx,
        response: ::serde_json::Value,
    ) -> ::anyhow::Result<()> {
        send_message(
            server_tx,
            ::axum::extract::ws::Message::Text(response.to_string().into()),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::test_support::*;
    use super::*;

    #[test]
    fn test_id() -> ::anyhow::Result<()> {
        assert_eq!(::serde_json::to_string(&Id(1))?, "1");
        assert_eq!(::serde_json::from_str::<Id>("1")?, Id(1));
        Ok(())
    }

    /// Returns the error of a call that is expected to fail.
    fn call_err<T>(
        result: Result<T, Box<dyn std::error::Error + Send + Sync>>,
    ) -> ::anyhow::Result<Box<dyn std::error::Error + Send + Sync>> {
        match result {
            Ok(_) => ::anyhow::bail!("expected an error, but the call succeeded"),
            Err(e) => Ok(e),
        }
    }

    /// Calls `request` on a new connection, and answers it with `result`.
    ///
    /// Returns the request the server received and the response of the call.
    async fn call_with_result<R>(
        request: R,
        result: ::serde_json::Value,
    ) -> ::anyhow::Result<(::serde_json::Value, <ApiClient as Api<R>>::Response)>
    where
        R: Into<Request>,
        ApiClient: Api<R>,
    {
        let (client, mut server_rx, server_tx) = connect();
        let (response, request) = ::tokio::try_join!(
            async { client.call(request).await.map_err(|e| ::anyhow::anyhow!(e)) },
            async {
                let request = recv_request(&mut server_rx).await?;
                send_response(
                    &server_tx,
                    ::serde_json::json!({"jsonrpc": "2.0", "id": request["id"], "result": result}),
                )?;
                ::anyhow::Ok(request)
            }
        )?;
        Ok((request, response))
    }

    // The following tests check the request and the response of each method.
    // The expected formats follow the Remote API documentation of Bitburner:
    // <https://github.com/bitburner-official/bitburner-src/blob/dev/src/Documentation/doc/en/programming/remote_api.md>

    #[tokio::test]
    async fn test_delete_file() -> ::anyhow::Result<()> {
        let (request, response) = call_with_result(
            DeleteFile {
                filename: "a.js".to_string(),
                server: "home".to_string(),
            },
            ::serde_json::json!("OK"),
        )
        .await?;
        assert_eq!(
            request,
            ::serde_json::json!({
                "jsonrpc": "2.0",
                "id": 1,
                "method": "deleteFile",
                "params": {"filename": "a.js", "server": "home"},
            })
        );
        assert_eq!(response.0, "OK");
        Ok(())
    }

    #[tokio::test]
    async fn test_get_file() -> ::anyhow::Result<()> {
        let (request, response) = call_with_result(
            GetFile {
                filename: "a.js".to_string(),
                server: "home".to_string(),
            },
            ::serde_json::json!("content"),
        )
        .await?;
        assert_eq!(
            request,
            ::serde_json::json!({
                "jsonrpc": "2.0",
                "id": 1,
                "method": "getFile",
                "params": {"filename": "a.js", "server": "home"},
            })
        );
        assert_eq!(response.0, "content");
        Ok(())
    }

    #[tokio::test]
    async fn test_get_file_names() -> ::anyhow::Result<()> {
        let (request, response) = call_with_result(
            GetFileNames {
                server: "home".to_string(),
            },
            ::serde_json::json!(["a.js", "sub/b.txt"]),
        )
        .await?;
        assert_eq!(
            request,
            ::serde_json::json!({
                "jsonrpc": "2.0",
                "id": 1,
                "method": "getFileNames",
                "params": {"server": "home"},
            })
        );
        assert_eq!(
            response.0,
            vec!["a.js".to_string(), "sub/b.txt".to_string()]
        );
        Ok(())
    }

    #[tokio::test]
    async fn test_get_file_metadata() -> ::anyhow::Result<()> {
        let (request, response) = call_with_result(
            GetFileMetadata {
                filename: "a.js".to_string(),
                server: "home".to_string(),
            },
            // `size` is not read.
            ::serde_json::json!({
                "filename": "a.js",
                "size": 7,
                "atime": 1765000000003_i64,
                "btime": 1765000000001_i64,
                "mtime": 1765000000002_i64,
            }),
        )
        .await?;
        assert_eq!(
            request,
            ::serde_json::json!({
                "jsonrpc": "2.0",
                "id": 1,
                "method": "getFileMetadata",
                "params": {"filename": "a.js", "server": "home"},
            })
        );
        assert_eq!(response.filename, "a.js");
        assert_eq!(response.atime, 1765000000003);
        assert_eq!(response.btime, 1765000000001);
        assert_eq!(response.mtime, 1765000000002);
        Ok(())
    }

    #[tokio::test]
    async fn test_get_all_file_metadata() -> ::anyhow::Result<()> {
        let (request, response) = call_with_result(
            GetAllFileMetadata {
                server: "home".to_string(),
            },
            // `size` is not read.
            ::serde_json::json!([
                {
                    "filename": "a.js",
                    "size": 7,
                    "atime": 1765000000003_i64,
                    "btime": 1765000000001_i64,
                    "mtime": 1765000000002_i64,
                },
                {
                    "filename": "sub/b.txt",
                    "size": 9,
                    "atime": 1765000000006_i64,
                    "btime": 1765000000004_i64,
                    "mtime": 1765000000005_i64,
                },
            ]),
        )
        .await?;
        assert_eq!(
            request,
            ::serde_json::json!({
                "jsonrpc": "2.0",
                "id": 1,
                "method": "getAllFileMetadata",
                "params": {"server": "home"},
            })
        );
        assert_eq!(
            response
                .0
                .iter()
                .map(|it| (it.filename.as_str(), it.atime, it.btime, it.mtime))
                .collect::<Vec<_>>(),
            vec![
                ("a.js", 1765000000003, 1765000000001, 1765000000002),
                ("sub/b.txt", 1765000000006, 1765000000004, 1765000000005),
            ]
        );
        Ok(())
    }

    #[tokio::test]
    async fn test_calculate_ram() -> ::anyhow::Result<()> {
        let (request, response) = call_with_result(
            CalculateRam {
                filename: "a.js".to_string(),
                server: "home".to_string(),
            },
            ::serde_json::json!(1.6),
        )
        .await?;
        assert_eq!(
            request,
            ::serde_json::json!({
                "jsonrpc": "2.0",
                "id": 1,
                "method": "calculateRam",
                "params": {"filename": "a.js", "server": "home"},
            })
        );
        assert_eq!(response.0, 1.6);
        // An integer is also a number in JSON.
        let (_, response) = call_with_result(
            CalculateRam {
                filename: "a.js".to_string(),
                server: "home".to_string(),
            },
            ::serde_json::json!(2),
        )
        .await?;
        assert_eq!(response.0, 2.0);
        Ok(())
    }

    #[tokio::test]
    async fn test_get_definition_file() -> ::anyhow::Result<()> {
        let (request, response) =
            call_with_result(GetDefinitionFile, ::serde_json::json!("d.ts")).await?;
        // The documentation omits `params`. `null` is sent instead, and it is ignored by Bitburner.
        assert_eq!(
            request,
            ::serde_json::json!({
                "jsonrpc": "2.0",
                "id": 1,
                "method": "getDefinitionFile",
                "params": null,
            })
        );
        assert_eq!(response.0, "d.ts");
        Ok(())
    }

    #[tokio::test]
    async fn test_get_save_file() -> ::anyhow::Result<()> {
        let (request, response) = call_with_result(
            GetSaveFile,
            ::serde_json::json!({"identifier": "id", "binary": true, "save": "data"}),
        )
        .await?;
        // The documentation omits `params`. `null` is sent instead, and it is ignored by Bitburner.
        assert_eq!(
            request,
            ::serde_json::json!({
                "jsonrpc": "2.0",
                "id": 1,
                "method": "getSaveFile",
                "params": null,
            })
        );
        assert_eq!(response.identifier, "id");
        assert!(response.binary);
        assert_eq!(response.save, "data");
        Ok(())
    }

    #[tokio::test]
    async fn test_get_all_servers() -> ::anyhow::Result<()> {
        let (request, response) = call_with_result(
            GetAllServers,
            ::serde_json::json!([
                {"hostname": "home", "hasAdminRights": true, "purchasedByPlayer": true},
                {"hostname": "n00dles", "hasAdminRights": true, "purchasedByPlayer": false},
                {"hostname": "foodnstuff", "hasAdminRights": false, "purchasedByPlayer": false},
            ]),
        )
        .await?;
        // The documentation omits `params`. `null` is sent instead, and it is ignored by Bitburner.
        assert_eq!(
            request,
            ::serde_json::json!({
                "jsonrpc": "2.0",
                "id": 1,
                "method": "getAllServers",
                "params": null,
            })
        );
        assert_eq!(
            response
                .0
                .iter()
                .map(|it| (
                    it.hostname.as_str(),
                    it.has_admin_rights,
                    it.purchased_by_player
                ))
                .collect::<Vec<_>>(),
            vec![
                ("home", true, true),
                ("n00dles", true, false),
                ("foodnstuff", false, false),
            ]
        );
        Ok(())
    }

    #[tokio::test]
    async fn test_push_file() -> ::anyhow::Result<()> {
        let (request, response) = call_with_result(
            PushFile {
                filename: "a.js".to_string(),
                content: "content".to_string(),
                server: "home".to_string(),
            },
            ::serde_json::json!("OK"),
        )
        .await?;
        assert_eq!(
            request,
            ::serde_json::json!({
                "jsonrpc": "2.0",
                "id": 1,
                "method": "pushFile",
                "params": {"filename": "a.js", "content": "content", "server": "home"},
            })
        );
        assert_eq!(response.0, "OK");
        Ok(())
    }

    #[tokio::test]
    async fn test_get_all_files() -> ::anyhow::Result<()> {
        let (request, response) = call_with_result(
            GetAllFiles {
                server: "home".to_string(),
            },
            ::serde_json::json!([
                {"filename": "a.js", "content": "content-a"},
                {"filename": "sub/b.txt", "content": "content-b"},
            ]),
        )
        .await?;
        assert_eq!(
            request,
            ::serde_json::json!({
                "jsonrpc": "2.0",
                "id": 1,
                "method": "getAllFiles",
                "params": {"server": "home"},
            })
        );
        assert_eq!(
            response
                .0
                .iter()
                .map(|it| (it.filename.as_str(), it.content.as_str()))
                .collect::<Vec<_>>(),
            vec![("a.js", "content-a"), ("sub/b.txt", "content-b")]
        );
        Ok(())
    }

    // In the following tests, the client side and the server side run with `try_join!`.
    // The client side never fails so that the test can inspect the result of the call.
    // When the server side fails, `try_join!` cancels the call instead of waiting forever.

    #[tokio::test]
    async fn test_call_ok() -> ::anyhow::Result<()> {
        let (client, mut server_rx, server_tx) = connect();
        let (result, request) = ::tokio::try_join!(
            async {
                ::anyhow::Ok(
                    client
                        .call(PushFile {
                            filename: "a.js".to_string(),
                            content: "content".to_string(),
                            server: "home".to_string(),
                        })
                        .await,
                )
            },
            async {
                let request = recv_request(&mut server_rx).await?;
                send_response(
                    &server_tx,
                    ::serde_json::json!({"jsonrpc": "2.0", "id": request["id"], "result": "OK"}),
                )?;
                ::anyhow::Ok(request)
            }
        )?;
        assert_eq!(
            request,
            ::serde_json::json!({
                "jsonrpc": "2.0",
                "id": 1,
                "method": "pushFile",
                "params": {"filename": "a.js", "content": "content", "server": "home"},
            })
        );
        assert_eq!(result.map_err(|e| ::anyhow::anyhow!(e))?.0, "OK");
        Ok(())
    }

    #[tokio::test]
    async fn test_call_without_params() -> ::anyhow::Result<()> {
        let (client, mut server_rx, server_tx) = connect();
        let (result, request) = ::tokio::try_join!(
            async { ::anyhow::Ok(client.call(GetDefinitionFile).await) },
            async {
                let request = recv_request(&mut server_rx).await?;
                send_response(
                    &server_tx,
                    ::serde_json::json!({"jsonrpc": "2.0", "id": request["id"], "result": "d.ts"}),
                )?;
                ::anyhow::Ok(request)
            }
        )?;
        // `params` is not checked: it is currently sent as `null`.
        assert_eq!(request["jsonrpc"], "2.0");
        assert_eq!(request["id"], 1);
        assert_eq!(request["method"], "getDefinitionFile");
        assert_eq!(result.map_err(|e| ::anyhow::anyhow!(e))?.0, "d.ts");
        Ok(())
    }

    #[tokio::test]
    async fn test_call_error_response() -> ::anyhow::Result<()> {
        let (client, mut server_rx, server_tx) = connect();
        let (result, ()) = ::tokio::try_join!(
            async {
                ::anyhow::Ok(
                    client
                        .call(GetFile {
                            filename: "a.js".to_string(),
                            server: "home".to_string(),
                        })
                        .await,
                )
            },
            async {
                let request = recv_request(&mut server_rx).await?;
                send_response(
                    &server_tx,
                    ::serde_json::json!({
                        "jsonrpc": "2.0",
                        "id": request["id"],
                        "error": {"code": -32000, "message": "file not found"},
                    }),
                )
            }
        )?;
        let e = call_err(result)?;
        assert!(e.to_string().contains("file not found"), "{e}");
        Ok(())
    }

    #[tokio::test]
    async fn test_call_invalid_responses() -> ::anyhow::Result<()> {
        for response in [
            // Wrong version.
            ::serde_json::json!({"jsonrpc": "1.0", "id": 1, "result": "OK"}),
            // Neither result nor error.
            ::serde_json::json!({"jsonrpc": "2.0", "id": 1}),
            // Both result and error.
            ::serde_json::json!({
                "jsonrpc": "2.0",
                "id": 1,
                "result": "OK",
                "error": {"code": -32000, "message": "error"},
            }),
            // Result of an unexpected type.
            ::serde_json::json!({"jsonrpc": "2.0", "id": 1, "result": 1}),
        ] {
            let (client, mut server_rx, server_tx) = connect();
            let (result, ()) = ::tokio::try_join!(
                async { ::anyhow::Ok(client.call(GetDefinitionFile).await) },
                async {
                    recv_request(&mut server_rx).await?;
                    send_response(&server_tx, response.clone())
                }
            )?;
            assert!(result.is_err(), "{response}");
        }
        Ok(())
    }

    #[tokio::test]
    async fn test_call_responses_out_of_order() -> ::anyhow::Result<()> {
        let (client, mut server_rx, server_tx) = connect();
        let (result1, result2, ()) = ::tokio::try_join!(
            async { ::anyhow::Ok(client.call(GetDefinitionFile).await) },
            async { ::anyhow::Ok(client.call(GetDefinitionFile).await) },
            async {
                let request1 = recv_request(&mut server_rx).await?;
                let request2 = recv_request(&mut server_rx).await?;
                for request in [request2, request1] {
                    let id = request["id"].clone();
                    send_response(
                        &server_tx,
                        ::serde_json::json!({"jsonrpc": "2.0", "id": id, "result": format!("result{id}")}),
                    )?;
                }
                ::anyhow::Ok(())
            }
        )?;
        assert_eq!(result1.map_err(|e| ::anyhow::anyhow!(e))?.0, "result1");
        assert_eq!(result2.map_err(|e| ::anyhow::anyhow!(e))?.0, "result2");
        Ok(())
    }

    #[tokio::test]
    async fn test_call_skips_unrelated_messages() -> ::anyhow::Result<()> {
        let (client, mut server_rx, server_tx) = connect();
        let (result, ()) = ::tokio::try_join!(
            async { ::anyhow::Ok(client.call(GetDefinitionFile).await) },
            async {
                let request = recv_request(&mut server_rx).await?;
                for message in [
                    ::axum::extract::ws::Message::Ping(Default::default()),
                    ::axum::extract::ws::Message::Binary(Default::default()),
                    ::axum::extract::ws::Message::Text("not json".into()),
                ] {
                    send_message(&server_tx, message)?;
                }
                // Unknown id.
                send_response(
                    &server_tx,
                    ::serde_json::json!({"jsonrpc": "2.0", "id": 999, "result": "unknown"}),
                )?;
                send_response(
                    &server_tx,
                    ::serde_json::json!({"jsonrpc": "2.0", "id": request["id"], "result": "OK"}),
                )
            }
        )?;
        assert_eq!(result.map_err(|e| ::anyhow::anyhow!(e))?.0, "OK");
        Ok(())
    }

    #[tokio::test]
    async fn test_call_disconnected_while_waiting() -> ::anyhow::Result<()> {
        let (client, mut server_rx, server_tx) = connect();
        let (result, ()) = ::tokio::try_join!(
            async { ::anyhow::Ok(client.call(GetDefinitionFile).await) },
            async move {
                recv_request(&mut server_rx).await?;
                drop(server_tx);
                ::anyhow::Ok(())
            }
        )?;
        let e = call_err(result)?;
        assert_eq!(e.to_string(), "disconnected");
        client.closed().await;
        Ok(())
    }

    #[tokio::test]
    async fn test_call_after_closed() -> ::anyhow::Result<()> {
        let (client, _server_rx, server_tx) = connect();
        send_message(&server_tx, ::axum::extract::ws::Message::Close(None))?;
        client.closed().await;
        let e = call_err(client.call(GetDefinitionFile).await)?;
        assert_eq!(e.to_string(), "disconnected");
        Ok(())
    }
}
