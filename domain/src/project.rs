//! 开源项目领域模型。

use time::OffsetDateTime;

use crate::content::is_visible;

/// 开源项目
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OpenSourceProject {
    /// 持久化主键；仅用于管理端定位
    pub id: i64,
    /// URL 标识
    pub slug: String,
    /// 项目名称
    pub name: String,
    /// 摘要
    pub summary: String,
    /// Markdown 正文
    pub body: String,
    /// 标签
    pub tags: Vec<String>,
    /// 仓库地址
    pub repo_url: String,
    /// 项目主页或文档地址
    pub homepage_url: Option<String>,
    /// 主要语言
    pub language: Option<String>,
    /// 许可证
    pub license: Option<String>,
    /// 是否已归档
    pub archived: bool,
    /// 发布时间；为空或晚于当前时间时不可见
    pub published_at: Option<OffsetDateTime>,
    /// 更新时间
    pub updated_at: OffsetDateTime,
    /// 是否在主页优先展示
    pub featured: bool,
    /// 排序值
    pub order: i32,
}

impl OpenSourceProject {
    /// 在指定时刻是否对公众可见
    pub fn is_visible(&self, now: OffsetDateTime) -> bool {
        is_visible(self.published_at, now)
    }
}
