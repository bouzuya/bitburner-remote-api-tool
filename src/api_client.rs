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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_id() -> anyhow::Result<()> {
        assert_eq!(::serde_json::to_string(&Id(1))?, "1");
        assert_eq!(::serde_json::from_str::<Id>("1")?, Id(1));
        Ok(())
    }
}
