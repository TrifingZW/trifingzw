//! 作品集领域模型。

use time::OffsetDateTime;

use crate::{ExternalLink, content::is_visible};

/// 作品集条目
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PortfolioItem {
    /// 持久化主键；仅用于管理端定位
    pub id: i64,
    /// URL 标识
    pub slug: String,
    /// 标题
    pub title: String,
    /// 摘要
    pub summary: String,
    /// Markdown 正文
    pub body: String,
    /// 标签
    pub tags: Vec<String>,
    /// 项目时间描述
    pub period: Option<String>,
    /// 外部链接
    pub links: Vec<ExternalLink>,
    /// 发布时间；为空或晚于当前时间时不可见
    pub published_at: Option<OffsetDateTime>,
    /// 更新时间
    pub updated_at: OffsetDateTime,
    /// 是否在主页优先展示
    pub featured: bool,
    /// 排序值
    pub order: i32,
}

impl PortfolioItem {
    /// 在指定时刻是否对公众可见
    pub fn is_visible(&self, now: OffsetDateTime) -> bool {
        is_visible(self.published_at, now)
    }
}
