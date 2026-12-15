use leptos::prelude::*;
use serde::{Deserialize, Serialize};

use crate::content::{ExternalLinkDto, SiteProfileDto};

#[cfg(feature = "ssr")]
use crate::error::IntoServerFn;

/// 管理端列表摘要
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ConsoleItemSummary {
    /// 内部主键
    pub id: i64,
    /// URL 标识
    pub slug: String,
    /// 标题或项目名
    pub title: String,
    /// 状态：draft / scheduled / published
    pub status: String,
    /// 原始发布时间展示
    pub published_at: Option<String>,
    /// 更新日期
    pub updated_at: String,
}

/// 内容统计
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ConsoleCounts {
    /// 总数
    pub total: usize,
    /// 已发布
    pub published: usize,
    /// 草稿
    pub draft: usize,
    /// 定时发布
    pub scheduled: usize,
}

/// 最近更新条目
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ConsoleRecentItem {
    /// 内容类型：articles / docs / portfolio / open-source
    pub kind: String,
    /// 内部主键
    pub id: i64,
    /// 标题
    pub title: String,
    /// 状态
    pub status: String,
    /// 更新日期
    pub updated_at: String,
}

/// 控制台概览
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ConsoleOverview {
    /// 文章统计
    pub articles: ConsoleCounts,
    /// 文档统计
    pub docs: ConsoleCounts,
    /// 作品统计
    pub portfolio: ConsoleCounts,
    /// 开源项目统计
    pub projects: ConsoleCounts,
    /// 最近更新
    pub recent: Vec<ConsoleRecentItem>,
}

/// 文章管理详情
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ArticleAdmin {
    /// 主键
    pub id: i64,
    /// slug
    pub slug: String,
    /// 标题
    pub title: String,
    /// 摘要
    pub summary: String,
    /// Markdown 正文
    pub body: String,
    /// 标签
    pub tags: Vec<String>,
    /// 发布时间输入值（UTC，YYYY-MM-DDTHH:mm）
    pub published_at: Option<String>,
    /// 更新日期
    pub updated_at: String,
    /// 是否精选
    pub featured: bool,
    /// 排序值
    pub order: i32,
}

/// 文章输入
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ArticleInput {
    /// slug
    pub slug: String,
    /// 标题
    pub title: String,
    /// 摘要
    pub summary: String,
    /// Markdown 正文
    pub body: String,
    /// 标签
    #[serde(default)]
    pub tags: Vec<String>,
    /// 发布时间输入值
    #[serde(default)]
    pub published_at: Option<String>,
    /// 是否精选
    #[serde(default)]
    pub featured: bool,
    /// 排序值
    #[serde(default)]
    pub order: i32,
}

/// 文档管理详情
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct DocAdmin {
    /// 主键
    pub id: i64,
    /// slug
    pub slug: String,
    /// 标题
    pub title: String,
    /// 摘要
    pub summary: String,
    /// Markdown 正文
    pub body: String,
    /// 标签
    pub tags: Vec<String>,
    /// 分组
    pub section: String,
    /// 分组排序
    pub section_order: i32,
    /// 组内排序
    pub order: i32,
    /// 发布时间输入值
    pub published_at: Option<String>,
    /// 更新日期
    pub updated_at: String,
}

/// 文档输入
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct DocInput {
    /// slug
    pub slug: String,
    /// 标题
    pub title: String,
    /// 摘要
    pub summary: String,
    /// Markdown 正文
    pub body: String,
    /// 标签
    #[serde(default)]
    pub tags: Vec<String>,
    /// 分组
    pub section: String,
    /// 分组排序
    #[serde(default)]
    pub section_order: i32,
    /// 组内排序
    #[serde(default)]
    pub order: i32,
    /// 发布时间输入值
    #[serde(default)]
    pub published_at: Option<String>,
}

/// 作品管理详情
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PortfolioAdmin {
    /// 主键
    pub id: i64,
    /// slug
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
    pub links: Vec<ExternalLinkDto>,
    /// 发布时间输入值
    pub published_at: Option<String>,
    /// 更新日期
    pub updated_at: String,
    /// 是否精选
    pub featured: bool,
    /// 排序值
    pub order: i32,
}

/// 作品输入
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PortfolioInput {
    /// slug
    pub slug: String,
    /// 标题
    pub title: String,
    /// 摘要
    pub summary: String,
    /// Markdown 正文
    pub body: String,
    /// 标签
    #[serde(default)]
    pub tags: Vec<String>,
    /// 项目时间描述
    #[serde(default)]
    pub period: Option<String>,
    /// 外部链接
    #[serde(default)]
    pub links: Vec<ExternalLinkDto>,
    /// 发布时间输入值
    #[serde(default)]
    pub published_at: Option<String>,
    /// 是否精选
    #[serde(default)]
    pub featured: bool,
    /// 排序值
    #[serde(default)]
    pub order: i32,
}

/// 开源项目管理详情
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProjectAdmin {
    /// 主键
    pub id: i64,
    /// slug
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
    /// 主页地址
    pub homepage_url: Option<String>,
    /// 主要语言
    pub language: Option<String>,
    /// 许可证
    pub license: Option<String>,
    /// 是否归档
    pub archived: bool,
    /// 是否精选
    pub featured: bool,
    /// 排序值
    pub order: i32,
    /// 发布时间输入值
    pub published_at: Option<String>,
    /// 更新日期
    pub updated_at: String,
}

/// 开源项目输入
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProjectInput {
    /// slug
    pub slug: String,
    /// 项目名称
    pub name: String,
    /// 摘要
    pub summary: String,
    /// Markdown 正文
    pub body: String,
    /// 标签
    #[serde(default)]
    pub tags: Vec<String>,
    /// 仓库地址
    pub repo_url: String,
    /// 主页地址
    #[serde(default)]
    pub homepage_url: Option<String>,
    /// 主要语言
    #[serde(default)]
    pub language: Option<String>,
    /// 许可证
    #[serde(default)]
    pub license: Option<String>,
    /// 是否归档
    #[serde(default)]
    pub archived: bool,
    /// 是否精选
    #[serde(default)]
    pub featured: bool,
    /// 排序值
    #[serde(default)]
    pub order: i32,
    /// 发布时间输入值
    #[serde(default)]
    pub published_at: Option<String>,
}

/// 站点资料输入
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SiteProfileInput {
    /// 名称
    pub name: String,
    /// 一句话定位
    pub headline: String,
    /// 简介
    pub bio: String,
    /// 外部链接
    #[serde(default)]
    pub links: Vec<ExternalLinkDto>,
}

/// 控制台概览
#[server]
pub async fn console_dashboard() -> Result<ConsoleOverview, ServerFnError> {
    ensure_admin().await?;
    let pool = infra::context::pool().into_server_fn()?;
    let now = time::OffsetDateTime::now_utc();

    let articles = infra::content::admin_list_articles(&pool).await.into_server_fn()?;
    let docs = infra::content::admin_list_docs(&pool).await.into_server_fn()?;
    let portfolio = infra::content::admin_list_portfolio(&pool).await.into_server_fn()?;
    let projects = infra::content::admin_list_projects(&pool).await.into_server_fn()?;

    let mut recent = Vec::new();
    for item in &articles {
        recent.push((
            item.updated_at,
            ConsoleRecentItem {
                kind: "articles".to_string(),
                id: item.id,
                title: item.title.clone(),
                status: status_of(item.published_at, now).to_string(),
                updated_at: domain::format_date(item.updated_at),
            },
        ));
    }
    for item in &docs {
        recent.push((
            item.updated_at,
            ConsoleRecentItem {
                kind: "docs".to_string(),
                id: item.id,
                title: item.title.clone(),
                status: status_of(item.published_at, now).to_string(),
                updated_at: domain::format_date(item.updated_at),
            },
        ));
    }
    for item in &portfolio {
        recent.push((
            item.updated_at,
            ConsoleRecentItem {
                kind: "portfolio".to_string(),
                id: item.id,
                title: item.title.clone(),
                status: status_of(item.published_at, now).to_string(),
                updated_at: domain::format_date(item.updated_at),
            },
        ));
    }
    for item in &projects {
        recent.push((
            item.updated_at,
            ConsoleRecentItem {
                kind: "open-source".to_string(),
                id: item.id,
                title: item.name.clone(),
                status: status_of(item.published_at, now).to_string(),
                updated_at: domain::format_date(item.updated_at),
            },
        ));
    }
    recent.sort_by_key(|item| std::cmp::Reverse(item.0));
    let recent = recent.into_iter().take(8).map(|(_, item)| item).collect();

    Ok(ConsoleOverview {
        articles: counts(articles.iter().map(|item| item.published_at), now),
        docs: counts(docs.iter().map(|item| item.published_at), now),
        portfolio: counts(portfolio.iter().map(|item| item.published_at), now),
        projects: counts(projects.iter().map(|item| item.published_at), now),
        recent,
    })
}

/// 管理端文章列表
#[server]
pub async fn console_list_articles() -> Result<Vec<ConsoleItemSummary>, ServerFnError> {
    ensure_admin().await?;
    let pool = infra::context::pool().into_server_fn()?;
    let now = time::OffsetDateTime::now_utc();
    let items = infra::content::admin_list_articles(&pool).await.into_server_fn()?;

    Ok(items
        .iter()
        .map(|item| ConsoleItemSummary {
            id: item.id,
            slug: item.slug.clone(),
            title: item.title.clone(),
            status: status_of(item.published_at, now).to_string(),
            published_at: item.published_at.map(format_datetime_input),
            updated_at: domain::format_date(item.updated_at),
        })
        .collect())
}

/// 管理端读取文章
#[server]
pub async fn console_get_article(id: i64) -> Result<Option<ArticleAdmin>, ServerFnError> {
    ensure_admin().await?;
    let pool = infra::context::pool().into_server_fn()?;
    let item = infra::content::get_article_by_id(&pool, id).await.into_server_fn()?;

    Ok(item.as_ref().map(map_article_admin))
}

/// 创建文章
#[server]
pub async fn console_create_article(input: ArticleInput) -> Result<ArticleAdmin, ServerFnError> {
    ensure_admin().await?;
    let pool = infra::context::pool().into_server_fn()?;
    let article = build_article(&input, time::OffsetDateTime::now_utc()).into_server_fn()?;
    let saved = infra::content::create_article(&pool, &article).await.into_server_fn()?;

    Ok(map_article_admin(&saved))
}

/// 更新文章
#[server]
pub async fn console_update_article(
    id: i64,
    input: ArticleInput,
) -> Result<ArticleAdmin, ServerFnError> {
    ensure_admin().await?;
    let pool = infra::context::pool().into_server_fn()?;
    let article = build_article(&input, time::OffsetDateTime::now_utc()).into_server_fn()?;
    let saved = infra::content::update_article(&pool, id, &article).await.into_server_fn()?;

    saved.as_ref().map(map_article_admin).ok_or_else(|| not_found("文章"))
}

/// 删除文章
#[server]
pub async fn console_delete_article(id: i64) -> Result<(), ServerFnError> {
    ensure_admin().await?;
    let pool = infra::context::pool().into_server_fn()?;
    infra::content::delete_article(&pool, id).await.into_server_fn()?;

    Ok(())
}

/// 管理端文档列表
#[server]
pub async fn console_list_docs() -> Result<Vec<ConsoleItemSummary>, ServerFnError> {
    ensure_admin().await?;
    let pool = infra::context::pool().into_server_fn()?;
    let now = time::OffsetDateTime::now_utc();
    let items = infra::content::admin_list_docs(&pool).await.into_server_fn()?;

    Ok(items
        .iter()
        .map(|item| ConsoleItemSummary {
            id: item.id,
            slug: item.slug.clone(),
            title: item.title.clone(),
            status: status_of(item.published_at, now).to_string(),
            published_at: item.published_at.map(format_datetime_input),
            updated_at: domain::format_date(item.updated_at),
        })
        .collect())
}

/// 管理端读取文档
#[server]
pub async fn console_get_doc(id: i64) -> Result<Option<DocAdmin>, ServerFnError> {
    ensure_admin().await?;
    let pool = infra::context::pool().into_server_fn()?;
    let item = infra::content::get_doc_by_id(&pool, id).await.into_server_fn()?;

    Ok(item.as_ref().map(map_doc_admin))
}

/// 创建文档
#[server]
pub async fn console_create_doc(input: DocInput) -> Result<DocAdmin, ServerFnError> {
    ensure_admin().await?;
    let pool = infra::context::pool().into_server_fn()?;
    let doc = build_doc(&input, time::OffsetDateTime::now_utc()).into_server_fn()?;
    let saved = infra::content::create_doc(&pool, &doc).await.into_server_fn()?;

    Ok(map_doc_admin(&saved))
}

/// 更新文档
#[server]
pub async fn console_update_doc(id: i64, input: DocInput) -> Result<DocAdmin, ServerFnError> {
    ensure_admin().await?;
    let pool = infra::context::pool().into_server_fn()?;
    let doc = build_doc(&input, time::OffsetDateTime::now_utc()).into_server_fn()?;
    let saved = infra::content::update_doc(&pool, id, &doc).await.into_server_fn()?;

    saved.as_ref().map(map_doc_admin).ok_or_else(|| not_found("文档"))
}

/// 删除文档
#[server]
pub async fn console_delete_doc(id: i64) -> Result<(), ServerFnError> {
    ensure_admin().await?;
    let pool = infra::context::pool().into_server_fn()?;
    infra::content::delete_doc(&pool, id).await.into_server_fn()?;

    Ok(())
}

/// 管理端作品列表
#[server]
pub async fn console_list_portfolio() -> Result<Vec<ConsoleItemSummary>, ServerFnError> {
    ensure_admin().await?;
    let pool = infra::context::pool().into_server_fn()?;
    let now = time::OffsetDateTime::now_utc();
    let items = infra::content::admin_list_portfolio(&pool).await.into_server_fn()?;

    Ok(items
        .iter()
        .map(|item| ConsoleItemSummary {
            id: item.id,
            slug: item.slug.clone(),
            title: item.title.clone(),
            status: status_of(item.published_at, now).to_string(),
            published_at: item.published_at.map(format_datetime_input),
            updated_at: domain::format_date(item.updated_at),
        })
        .collect())
}

/// 管理端读取作品
#[server]
pub async fn console_get_portfolio(id: i64) -> Result<Option<PortfolioAdmin>, ServerFnError> {
    ensure_admin().await?;
    let pool = infra::context::pool().into_server_fn()?;
    let item = infra::content::get_portfolio_by_id(&pool, id).await.into_server_fn()?;

    Ok(item.as_ref().map(map_portfolio_admin))
}

/// 创建作品
#[server]
pub async fn console_create_portfolio(
    input: PortfolioInput,
) -> Result<PortfolioAdmin, ServerFnError> {
    ensure_admin().await?;
    let pool = infra::context::pool().into_server_fn()?;
    let item = build_portfolio(&input, time::OffsetDateTime::now_utc()).into_server_fn()?;
    let saved = infra::content::create_portfolio_item(&pool, &item).await.into_server_fn()?;

    Ok(map_portfolio_admin(&saved))
}

/// 更新作品
#[server]
pub async fn console_update_portfolio(
    id: i64,
    input: PortfolioInput,
) -> Result<PortfolioAdmin, ServerFnError> {
    ensure_admin().await?;
    let pool = infra::context::pool().into_server_fn()?;
    let item = build_portfolio(&input, time::OffsetDateTime::now_utc()).into_server_fn()?;
    let saved = infra::content::update_portfolio_item(&pool, id, &item).await.into_server_fn()?;

    saved.as_ref().map(map_portfolio_admin).ok_or_else(|| not_found("作品"))
}

/// 删除作品
#[server]
pub async fn console_delete_portfolio(id: i64) -> Result<(), ServerFnError> {
    ensure_admin().await?;
    let pool = infra::context::pool().into_server_fn()?;
    infra::content::delete_portfolio_item(&pool, id).await.into_server_fn()?;

    Ok(())
}

/// 管理端开源项目列表
#[server]
pub async fn console_list_open_source() -> Result<Vec<ConsoleItemSummary>, ServerFnError> {
    ensure_admin().await?;
    let pool = infra::context::pool().into_server_fn()?;
    let now = time::OffsetDateTime::now_utc();
    let items = infra::content::admin_list_projects(&pool).await.into_server_fn()?;

    Ok(items
        .iter()
        .map(|item| ConsoleItemSummary {
            id: item.id,
            slug: item.slug.clone(),
            title: item.name.clone(),
            status: status_of(item.published_at, now).to_string(),
            published_at: item.published_at.map(format_datetime_input),
            updated_at: domain::format_date(item.updated_at),
        })
        .collect())
}

/// 管理端读取开源项目
#[server]
pub async fn console_get_open_source(id: i64) -> Result<Option<ProjectAdmin>, ServerFnError> {
    ensure_admin().await?;
    let pool = infra::context::pool().into_server_fn()?;
    let item = infra::content::get_project_by_id(&pool, id).await.into_server_fn()?;

    Ok(item.as_ref().map(map_project_admin))
}

/// 创建开源项目
#[server]
pub async fn console_create_open_source(
    input: ProjectInput,
) -> Result<ProjectAdmin, ServerFnError> {
    ensure_admin().await?;
    let pool = infra::context::pool().into_server_fn()?;
    let project = build_project(&input, time::OffsetDateTime::now_utc()).into_server_fn()?;
    let saved = infra::content::create_project(&pool, &project).await.into_server_fn()?;

    Ok(map_project_admin(&saved))
}

/// 更新开源项目
#[server]
pub async fn console_update_open_source(
    id: i64,
    input: ProjectInput,
) -> Result<ProjectAdmin, ServerFnError> {
    ensure_admin().await?;
    let pool = infra::context::pool().into_server_fn()?;
    let project = build_project(&input, time::OffsetDateTime::now_utc()).into_server_fn()?;
    let saved = infra::content::update_project(&pool, id, &project).await.into_server_fn()?;

    saved.as_ref().map(map_project_admin).ok_or_else(|| not_found("开源项目"))
}

/// 删除开源项目
#[server]
pub async fn console_delete_open_source(id: i64) -> Result<(), ServerFnError> {
    ensure_admin().await?;
    let pool = infra::context::pool().into_server_fn()?;
    infra::content::delete_project(&pool, id).await.into_server_fn()?;

    Ok(())
}

/// 读取站点资料
#[server]
pub async fn console_get_site_profile() -> Result<SiteProfileDto, ServerFnError> {
    ensure_admin().await?;
    let pool = infra::context::pool().into_server_fn()?;
    let profile = infra::content::get_site_profile(&pool).await.into_server_fn()?;

    Ok(map_site_profile(&profile))
}

/// 保存站点资料
#[server]
pub async fn console_save_site_profile(
    input: SiteProfileInput,
) -> Result<SiteProfileDto, ServerFnError> {
    ensure_admin().await?;
    let pool = infra::context::pool().into_server_fn()?;
    let profile = build_site_profile(&input).into_server_fn()?;
    let saved = infra::content::save_site_profile(&pool, &profile, time::OffsetDateTime::now_utc())
        .await
        .into_server_fn()?;

    Ok(map_site_profile(&saved))
}

/// Markdown 预览
#[server]
pub async fn console_preview_markdown(body: String) -> Result<String, ServerFnError> {
    ensure_admin().await?;

    Ok(infra::content::render_markdown(&body))
}

#[cfg(feature = "ssr")]
async fn ensure_admin() -> Result<(), ServerFnError> {
    infra::context::require_admin().await.into_server_fn()?;

    Ok(())
}

#[cfg(feature = "ssr")]
fn not_found(kind: &str) -> ServerFnError {
    ServerFnError::ServerError(format!("资源不存在：{kind}"))
}

#[cfg(feature = "ssr")]
fn status_of(
    published_at: Option<time::OffsetDateTime>,
    now: time::OffsetDateTime,
) -> &'static str {
    match published_at {
        None => "draft",
        Some(value) if value <= now => "published",
        Some(_) => "scheduled",
    }
}

#[cfg(feature = "ssr")]
fn counts(
    published: impl Iterator<Item = Option<time::OffsetDateTime>>,
    now: time::OffsetDateTime,
) -> ConsoleCounts {
    let mut result = ConsoleCounts {
        total: 0,
        published: 0,
        draft: 0,
        scheduled: 0,
    };

    for value in published {
        result.total += 1;
        match status_of(value, now) {
            "published" => result.published += 1,
            "scheduled" => result.scheduled += 1,
            _ => result.draft += 1,
        }
    }

    result
}

#[cfg(feature = "ssr")]
fn format_datetime_input(value: time::OffsetDateTime) -> String {
    let value = value.to_offset(time::UtcOffset::UTC);
    format!(
        "{:04}-{:02}-{:02}T{:02}:{:02}",
        value.year(),
        u8::from(value.month()),
        value.day(),
        value.hour(),
        value.minute()
    )
}

#[cfg(feature = "ssr")]
fn parse_published_at(raw: Option<&str>) -> Result<Option<time::OffsetDateTime>, infra::AppError> {
    let Some(raw) = raw.map(str::trim).filter(|value| !value.is_empty()) else {
        return Ok(None);
    };
    if raw.eq_ignore_ascii_case("now") {
        return Ok(Some(time::OffsetDateTime::now_utc()));
    }

    let normalized = if raw.len() == 16 && raw.as_bytes().get(10) == Some(&b'T') {
        format!("{raw}:00Z")
    } else if raw.len() == 19 && raw.as_bytes().get(10) == Some(&b'T') {
        format!("{raw}Z")
    } else {
        raw.to_string()
    };

    time::OffsetDateTime::parse(&normalized, &time::format_description::well_known::Rfc3339)
        .map(Some)
        .map_err(|error| {
            domain::DomainError::InvalidInput(format!("发布时间格式无效：{error}")).into()
        })
}

#[cfg(feature = "ssr")]
fn normalize_tags(tags: Vec<String>) -> Result<Vec<String>, infra::AppError> {
    let mut normalized = Vec::with_capacity(tags.len());
    for tag in tags {
        let tag = tag.trim();
        domain::validate_required("标签", tag)?;
        normalized.push(tag.to_string());
    }

    Ok(normalized)
}

#[cfg(feature = "ssr")]
fn normalize_optional(value: Option<String>) -> Option<String> {
    value.map(|value| value.trim().to_string()).filter(|value| !value.is_empty())
}

#[cfg(feature = "ssr")]
fn build_links(links: Vec<ExternalLinkDto>) -> Result<Vec<domain::ExternalLink>, infra::AppError> {
    links
        .into_iter()
        .map(|link| {
            let link = domain::ExternalLink {
                label: link.label.trim().to_string(),
                url: link.url.trim().to_string(),
            };
            link.validate()?;
            Ok(link)
        })
        .collect()
}

#[cfg(feature = "ssr")]
fn map_links(links: &[domain::ExternalLink]) -> Vec<ExternalLinkDto> {
    links
        .iter()
        .map(|link| ExternalLinkDto {
            label: link.label.clone(),
            url: link.url.clone(),
        })
        .collect()
}

#[cfg(feature = "ssr")]
fn build_article(
    input: &ArticleInput,
    now: time::OffsetDateTime,
) -> Result<domain::Article, infra::AppError> {
    let slug = input.slug.trim().to_string();
    domain::validate_slug(&slug)?;
    domain::validate_required("title", &input.title)?;
    domain::validate_required("summary", &input.summary)?;
    domain::validate_required("body", &input.body)?;

    Ok(domain::Article {
        id: 0,
        slug,
        title: input.title.trim().to_string(),
        summary: input.summary.trim().to_string(),
        body: input.body.clone(),
        tags: normalize_tags(input.tags.clone())?,
        published_at: parse_published_at(input.published_at.as_deref())?,
        updated_at: now,
        featured: input.featured,
        order: input.order,
    })
}

#[cfg(feature = "ssr")]
fn map_article_admin(article: &domain::Article) -> ArticleAdmin {
    ArticleAdmin {
        id: article.id,
        slug: article.slug.clone(),
        title: article.title.clone(),
        summary: article.summary.clone(),
        body: article.body.clone(),
        tags: article.tags.clone(),
        published_at: article.published_at.map(format_datetime_input),
        updated_at: domain::format_date(article.updated_at),
        featured: article.featured,
        order: article.order,
    }
}

#[cfg(feature = "ssr")]
fn build_doc(input: &DocInput, now: time::OffsetDateTime) -> Result<domain::Doc, infra::AppError> {
    let slug = input.slug.trim().to_string();
    domain::validate_slug(&slug)?;
    domain::validate_required("title", &input.title)?;
    domain::validate_required("summary", &input.summary)?;
    domain::validate_required("section", &input.section)?;
    domain::validate_required("body", &input.body)?;

    Ok(domain::Doc {
        id: 0,
        slug,
        title: input.title.trim().to_string(),
        summary: input.summary.trim().to_string(),
        body: input.body.clone(),
        tags: normalize_tags(input.tags.clone())?,
        section: input.section.trim().to_string(),
        section_order: input.section_order,
        order: input.order,
        published_at: parse_published_at(input.published_at.as_deref())?,
        updated_at: now,
    })
}

#[cfg(feature = "ssr")]
fn map_doc_admin(doc: &domain::Doc) -> DocAdmin {
    DocAdmin {
        id: doc.id,
        slug: doc.slug.clone(),
        title: doc.title.clone(),
        summary: doc.summary.clone(),
        body: doc.body.clone(),
        tags: doc.tags.clone(),
        section: doc.section.clone(),
        section_order: doc.section_order,
        order: doc.order,
        published_at: doc.published_at.map(format_datetime_input),
        updated_at: domain::format_date(doc.updated_at),
    }
}

#[cfg(feature = "ssr")]
fn build_portfolio(
    input: &PortfolioInput,
    now: time::OffsetDateTime,
) -> Result<domain::PortfolioItem, infra::AppError> {
    let slug = input.slug.trim().to_string();
    domain::validate_slug(&slug)?;
    domain::validate_required("title", &input.title)?;
    domain::validate_required("summary", &input.summary)?;
    domain::validate_required("body", &input.body)?;

    Ok(domain::PortfolioItem {
        id: 0,
        slug,
        title: input.title.trim().to_string(),
        summary: input.summary.trim().to_string(),
        body: input.body.clone(),
        tags: normalize_tags(input.tags.clone())?,
        period: normalize_optional(input.period.clone()),
        links: build_links(input.links.clone())?,
        published_at: parse_published_at(input.published_at.as_deref())?,
        updated_at: now,
        featured: input.featured,
        order: input.order,
    })
}

#[cfg(feature = "ssr")]
fn map_portfolio_admin(item: &domain::PortfolioItem) -> PortfolioAdmin {
    PortfolioAdmin {
        id: item.id,
        slug: item.slug.clone(),
        title: item.title.clone(),
        summary: item.summary.clone(),
        body: item.body.clone(),
        tags: item.tags.clone(),
        period: item.period.clone(),
        links: map_links(&item.links),
        published_at: item.published_at.map(format_datetime_input),
        updated_at: domain::format_date(item.updated_at),
        featured: item.featured,
        order: item.order,
    }
}

#[cfg(feature = "ssr")]
fn build_project(
    input: &ProjectInput,
    now: time::OffsetDateTime,
) -> Result<domain::OpenSourceProject, infra::AppError> {
    let slug = input.slug.trim().to_string();
    domain::validate_slug(&slug)?;
    domain::validate_required("name", &input.name)?;
    domain::validate_required("summary", &input.summary)?;
    domain::validate_required("body", &input.body)?;

    let repo_url = input.repo_url.trim().to_string();
    domain::validate_required("repo_url", &repo_url)?;
    domain::ExternalLink {
        label: "repo_url".to_string(),
        url: repo_url.clone(),
    }
    .validate()?;

    let homepage_url = normalize_optional(input.homepage_url.clone());
    if let Some(url) = &homepage_url {
        domain::ExternalLink {
            label: "homepage_url".to_string(),
            url: url.clone(),
        }
        .validate()?;
    }

    Ok(domain::OpenSourceProject {
        id: 0,
        slug,
        name: input.name.trim().to_string(),
        summary: input.summary.trim().to_string(),
        body: input.body.clone(),
        tags: normalize_tags(input.tags.clone())?,
        repo_url,
        homepage_url,
        language: normalize_optional(input.language.clone()),
        license: normalize_optional(input.license.clone()),
        archived: input.archived,
        published_at: parse_published_at(input.published_at.as_deref())?,
        updated_at: now,
        featured: input.featured,
        order: input.order,
    })
}

#[cfg(feature = "ssr")]
fn map_project_admin(project: &domain::OpenSourceProject) -> ProjectAdmin {
    ProjectAdmin {
        id: project.id,
        slug: project.slug.clone(),
        name: project.name.clone(),
        summary: project.summary.clone(),
        body: project.body.clone(),
        tags: project.tags.clone(),
        repo_url: project.repo_url.clone(),
        homepage_url: project.homepage_url.clone(),
        language: project.language.clone(),
        license: project.license.clone(),
        archived: project.archived,
        featured: project.featured,
        order: project.order,
        published_at: project.published_at.map(format_datetime_input),
        updated_at: domain::format_date(project.updated_at),
    }
}

#[cfg(feature = "ssr")]
fn build_site_profile(input: &SiteProfileInput) -> Result<domain::SiteProfile, infra::AppError> {
    domain::validate_required("name", &input.name)?;
    domain::validate_required("headline", &input.headline)?;
    domain::validate_required("bio", &input.bio)?;

    Ok(domain::SiteProfile {
        name: input.name.trim().to_string(),
        headline: input.headline.trim().to_string(),
        bio: input.bio.trim().to_string(),
        links: build_links(input.links.clone())?,
    })
}

#[cfg(feature = "ssr")]
fn map_site_profile(profile: &domain::SiteProfile) -> SiteProfileDto {
    SiteProfileDto {
        name: profile.name.clone(),
        headline: profile.headline.clone(),
        bio: profile.bio.clone(),
        links: map_links(&profile.links),
    }
}
