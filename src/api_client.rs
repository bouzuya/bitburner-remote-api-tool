use serde_json::ser;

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
        &mut self,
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
        &mut self,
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
        &mut self,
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
        &mut self,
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
        &mut self,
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
        &mut self,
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
        &mut self,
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
pub struct CalculateRamResult(pub i32);

impl Api<CalculateRam> for ApiClient {
    type Response = CalculateRamResult;

    async fn call(
        &mut self,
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
        &mut self,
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
        &mut self,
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
        &mut self,
        request: GetAllServers,
    ) -> Result<Self::Response, Box<dyn std::error::Error + Send + Sync>> {
        self.call_impl(request).await
    }
}

#[derive(Debug, Eq, Hash, PartialEq, ::serde::Deserialize, ::serde::Serialize)]
struct Id(u32);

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

#[derive(Debug, ::serde::Deserialize)]
struct JsonRpcResponseError {
    code: i32,
    message: String,
    data: Option<::serde_json::Value>,
}

pub struct ApiClient {
    next_id: u32,
    pending_requests: std::collections::HashMap<Id, Request>,
    socket: ::axum::extract::ws::WebSocket,
}

impl ApiClient {
    pub fn new(socket: ::axum::extract::ws::WebSocket) -> Self {
        Self {
            next_id: 1,
            pending_requests: std::collections::HashMap::new(),
            socket,
        }
    }

    async fn call_impl<T: Into<Request>, U: ::serde::de::DeserializeOwned>(
        &mut self,
        request: T,
    ) -> Result<U, Box<dyn std::error::Error + Send + Sync>> {
        const JSON_RPC_VERSION: &str = "2.0";

        let request: Request = request.into();

        let id = self.next_id;
        self.next_id += 1;
        self.pending_requests.insert(Id(id), request.clone());

        let message = JsonRpcRequest {
            jsonrpc: JSON_RPC_VERSION.to_owned(),
            id: Id(id),
            method_and_params: request,
        };
        let message = ::serde_json::to_string(&message).map_err(SendError::Serialize)?;
        let message =
            ::axum::extract::ws::Message::Text(::axum::extract::ws::Utf8Bytes::from(message));
        self.socket
            .send(message)
            .await
            .map_err(SendError::SocketSend)?;

        let message_result = self
            .socket
            .recv()
            .await
            .ok_or(SendError::NoReceivedMessage)?;
        let message = message_result.map_err(SendError::SocketReceive)?;
        let text = message
            .to_text()
            .map_err(SendError::ReceivedMessageToText)?;
        let response =
            ::serde_json::from_str::<JsonRpcResponse>(&text).map_err(SendError::Deserialize)?;

        if response.jsonrpc != JSON_RPC_VERSION {
            return Err(SendError::InvalidJsonRpcVersion)?;
        }

        let result = match (response.result, response.error) {
            (None, None) | (Some(_), Some(_)) => {
                return Err(SendError::InvalidJsonRpcResponse)?;
            }
            (Some(result), None) => result,
            (None, Some(e)) => {
                return Err(SendError::JsonRpcErrorResponse(e))?;
            }
        };

        let _pending_request = self
            .pending_requests
            .remove(&response.id)
            .ok_or(SendError::NoPendingRequest)?;

        let result = ::serde_json::from_value::<U>(result).map_err(SendError::DeserializeResult)?;
        return Ok(result);
    }
}

#[derive(Debug, ::thiserror::Error)]
enum SendError {
    #[error("deserialize")]
    Deserialize(::serde_json::Error),
    #[error("deserialize result")]
    DeserializeResult(::serde_json::Error),
    #[error("invalid json rpc response")]
    InvalidJsonRpcResponse,
    #[error("invalid json rpc version")]
    InvalidJsonRpcVersion,
    #[error("json rpc error response")]
    JsonRpcErrorResponse(JsonRpcResponseError),
    #[error("no pending request")]
    NoPendingRequest,
    #[error("no received message")]
    NoReceivedMessage,
    #[error("received message to text")]
    ReceivedMessageToText(::axum::Error),
    #[error("serialize")]
    Serialize(::serde_json::Error),
    #[error("socket receive")]
    SocketReceive(::axum::Error),
    #[error("socket send")]
    SocketSend(::axum::Error),
}

pub trait Api<R: Into<Request>> {
    type Response;

    async fn call(
        &mut self,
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

    // #[test]
    // fn test_() -> anyhow::Result<()> {
    //     let mut manager = JsonRpcManager {
    //         next_id: 1,
    //         pending_requests: std::collections::HashMap::new(),
    //     };
    //     let method = Method::GetAllServers;
    //     let id = manager.next_id;
    //     manager.next_id += 1;
    //     manager.pending_requests.insert(Id(id), method);
    //     let message = JsonRpcRequest {
    //         jsonrpc: "2.0".to_owned(),
    //         id,
    //         method_and_params: method,
    //     };
    //     let message = ::serde_json::to_string(&message)?;
    //     assert_eq!(message, "");
    //     Ok(())
    // }
}
