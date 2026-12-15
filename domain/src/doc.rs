//! 文档领域模型。

use time::OffsetDateTime;

use crate::content::is_visible;

/// 文档
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Doc {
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
    /// 所属分组
    pub section: String,
    /// 分组排序值
    pub section_order: i32,
    /// 分组内排序值
    pub order: i32,
    /// 发布时间；为空或晚于当前时间时不可见
    pub published_at: Option<OffsetDateTime>,
    /// 更新时间
    pub updated_at: OffsetDateTime,
}

impl Doc {
    /// 在指定时刻是否对公众可见
    pub fn is_visible(&self, now: OffsetDateTime) -> bool {
        is_visible(self.published_at, now)
    }
}
