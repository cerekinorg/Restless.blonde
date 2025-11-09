use anyhow::{Result, anyhow};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::io::{BufRead, BufReader, Write};
use std::net::TcpStream;

#[derive(Debug, Serialize, Deserialize)]
struct JsonRpcRequest {
    jsonrpc: String,
    method: String,
    params: Value,
    id: u64,
}

#[derive(Debug, Serialize, Deserialize)]
struct JsonRpcResponse {
    jsonrpc: String,
    result: Option<Value>,
    error: Option<Value>,
    id: u64,
}

pub struct AIClient {
    host: String,
    port: u16,
    request_id: u64,
}

impl AIClient {
    pub fn new(host: &str, port: u16) -> Self {
        Self {
            host: host.to_string(),
            port,
            request_id: 0,
        }
    }
    
    fn next_id(&mut self) -> u64 {
        self.request_id += 1;
        self.request_id
    }
    
    async fn send_request(&mut self, method: &str, params: Value) -> Result<Value> {
        let request = JsonRpcRequest {
            jsonrpc: "2.0".to_string(),
            method: method.to_string(),
            params,
            id: self.next_id(),
        };
        
        // Connect to BlondE server
        let addr = format!("{}:{}", self.host, self.port);
        let mut stream = TcpStream::connect(&addr)
            .map_err(|e| anyhow!("Failed to connect to BlondE server: {}", e))?;
        
        // Send request
        let request_json = serde_json::to_string(&request)?;
        writeln!(stream, "{}", request_json)?;
        stream.flush()?;
        
        // Read response
        let mut reader = BufReader::new(stream);
        let mut response_line = String::new();
        reader.read_line(&mut response_line)?;
        
        let response: JsonRpcResponse = serde_json::from_str(&response_line)?;
        
        if let Some(error) = response.error {
            return Err(anyhow!("RPC error: {:?}", error));
        }
        
        response.result.ok_or_else(|| anyhow!("No result in response"))
    }
    
    pub async fn chat(&mut self, message: &str, context: Option<&str>) -> Result<String> {
        let params = json!({
            "message": message,
            "context": context,
            "stream": false
        });
        
        let result = self.send_request("ai/chat", params).await?;
        
        result["response"]
            .as_str()
            .ok_or_else(|| anyhow!("Invalid response format"))
            .map(|s| s.to_string())
    }
    
    pub async fn complete(&mut self, prefix: &str, suffix: &str) -> Result<String> {
        let params = json!({
            "prefix": prefix,
            "suffix": suffix,
            "language": "auto"
        });
        
        let result = self.send_request("ai/complete", params).await?;
        
        result["completions"][0]["text"]
            .as_str()
            .ok_or_else(|| anyhow!("Invalid completion format"))
            .map(|s| s.to_string())
    }
    
    pub async fn edit(&mut self, file: &str, instruction: &str) -> Result<String> {
        let params = json!({
            "file": file,
            "instruction": instruction
        });
        
        let result = self.send_request("ai/edit", params).await?;
        
        result["edit"]["new_text"]
            .as_str()
            .ok_or_else(|| anyhow!("Invalid edit format"))
            .map(|s| s.to_string())
    }
}
