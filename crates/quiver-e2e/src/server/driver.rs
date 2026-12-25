use async_trait::async_trait;
use serde_json::Value;

use crate::protocol::Tree;

#[async_trait]
pub trait Driver: Send + Sync + 'static {
    async fn tree(&self) -> Tree;
    async fn click(
        &self,
        id: &str,
    ) -> std::result::Result<(), String>;
    async fn double_click(
        &self,
        id: &str,
    ) -> std::result::Result<(), String>;
    async fn hover(
        &self,
        id: &str,
    ) -> std::result::Result<(), String>;
    async fn right_click(
        &self,
        id: &str,
    ) -> std::result::Result<(), String> {
        Err(format!(
            "right-click on {id} is not supported by this driver"
        ))
    }
    async fn os_key(
        &self,
        keys: &str,
    ) -> std::result::Result<(), String> {
        Err(format!("OS keys {keys:?} are not supported by this driver"))
    }
    async fn type_text(
        &self,
        id: Option<&str>,
        text: &str,
    ) -> std::result::Result<(), String>;
    async fn key(
        &self,
        keys: &str,
    ) -> std::result::Result<(), String>;
    async fn scroll(
        &self,
        id: &str,
        dx: f32,
        dy: f32,
    ) -> std::result::Result<(), String>;
    async fn state(&self) -> Value;
    async fn logs(
        &self,
        n: usize,
    ) -> Vec<String>;
    async fn screenshot_png(&self) -> std::result::Result<Vec<u8>, String>;
    async fn resize(
        &self,
        width: f32,
        height: f32,
    ) -> std::result::Result<(), String>;
}
