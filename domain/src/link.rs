//! 外部链接模型。

use url::Url;

use crate::DomainError;

/// 带标签的外部链接
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExternalLink {
    /// 链接显示文案
    pub label: String,
    /// 链接地址
    pub url: String,
}

impl ExternalLink {
    /// 校验标签与 URL 协议
    pub fn validate(&self) -> Result<(), DomainError> {
        if self.label.trim().is_empty() {
            return Err(DomainError::InvalidInput("外部链接标签不能为空".to_string()));
        }

        let parsed = Url::parse(&self.url)
            .map_err(|error| DomainError::InvalidInput(format!("外部链接无效：{error}")))?;
        let valid_scheme = matches!(parsed.scheme(), "http" | "https");

        if !valid_scheme || parsed.host_str().is_none() {
            return Err(DomainError::InvalidInput(format!(
                "外部链接仅允许 http/https：{}",
                self.url
            )));
        }

        Ok(())
    }
}
