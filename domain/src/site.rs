//! 站点资料模型。

use crate::ExternalLink;

/// 站点资料
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SiteProfile {
    /// 站点与个人名称
    pub name: String,
    /// 一句话定位
    pub headline: String,
    /// 简介
    pub bio: String,
    /// 外部链接
    pub links: Vec<ExternalLink>,
}
