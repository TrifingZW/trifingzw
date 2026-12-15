use leptos::prelude::*;
use serde::{Deserialize, Serialize};

#[cfg(feature = "ssr")]
use crate::error::IntoServerFn;

/// 外部链接 DTO
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExternalLinkDto {
    /// 显示文案
    pub label: String,
    /// 链接地址
    pub url: String,
}

/// 站点资料 DTO
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SiteProfileDto {
    /// 站点与个人名称
    pub name: String,
    /// 一句话定位
    pub headline: String,
    /// 简介
    pub bio: String,
    /// 外部链接
    pub links: Vec<ExternalLinkDto>,
}

/// 文章摘要 DTO
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ArticleSummary {
    /// URL 标识
    pub slug: String,
    /// 标题
    pub title: String,
    /// 摘要
    pub summary: String,
    /// 标签
    pub tags: Vec<String>,
    /// 发布日期
    pub published_at: String,
}

/// 文章详情 DTO
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ArticleDetail {
    /// URL 标识
    pub slug: String,
    /// 标题
    pub title: String,
    /// 摘要
    pub summary: String,
    /// 渲染后的正文 HTML
    pub body_html: String,
    /// 标签
    pub tags: Vec<String>,
    /// 发布日期
    pub published_at: String,
    /// 更新日期
    pub updated_at: String,
    /// 是否精选
    pub featured: bool,
}

/// 文档摘要 DTO
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct DocSummary {
    /// URL 标识
    pub slug: String,
    /// 标题
    pub title: String,
    /// 摘要
    pub summary: String,
    /// 所属分组
    pub section: String,
    /// 文档排序值
    pub order: i32,
    /// 更新日期
    pub updated_at: String,
}

/// 文档分组 DTO
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct DocSection {
    /// 分组名称
    pub title: String,
    /// 分组内文档
    pub docs: Vec<DocSummary>,
}

/// 文档导航链接 DTO
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct DocLink {
    /// URL 标识
    pub slug: String,
    /// 标题
    pub title: String,
}

/// 文档详情 DTO
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct DocDetail {
    /// URL 标识
    pub slug: String,
    /// 标题
    pub title: String,
    /// 摘要
    pub summary: String,
    /// 渲染后的正文 HTML
    pub body_html: String,
    /// 标签
    pub tags: Vec<String>,
    /// 所属分组
    pub section: String,
    /// 发布日期
    pub published_at: String,
    /// 更新日期
    pub updated_at: String,
}

/// 文档详情页数据
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct DocPage {
    /// 当前文档
    pub doc: DocDetail,
    /// 上一篇
    pub prev: Option<DocLink>,
    /// 下一篇
    pub next: Option<DocLink>,
    /// 完整文档目录
    pub sections: Vec<DocSection>,
}

/// 作品集摘要 DTO
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PortfolioSummary {
    /// URL 标识
    pub slug: String,
    /// 标题
    pub title: String,
    /// 摘要
    pub summary: String,
    /// 标签
    pub tags: Vec<String>,
    /// 项目时间描述
    pub period: Option<String>,
    /// 发布日期
    pub published_at: String,
    /// 是否精选
    pub featured: bool,
}

/// 作品集详情 DTO
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PortfolioDetail {
    /// URL 标识
    pub slug: String,
    /// 标题
    pub title: String,
    /// 摘要
    pub summary: String,
    /// 渲染后的正文 HTML
    pub body_html: String,
    /// 标签
    pub tags: Vec<String>,
    /// 项目时间描述
    pub period: Option<String>,
    /// 外部链接
    pub links: Vec<ExternalLinkDto>,
    /// 发布日期
    pub published_at: String,
    /// 更新日期
    pub updated_at: String,
    /// 是否精选
    pub featured: bool,
}

/// 开源项目摘要 DTO
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProjectSummary {
    /// URL 标识
    pub slug: String,
    /// 项目名称
    pub name: String,
    /// 摘要
    pub summary: String,
    /// 标签
    pub tags: Vec<String>,
    /// 发布日期
    pub published_at: String,
    /// 主要语言
    pub language: Option<String>,
    /// 许可证
    pub license: Option<String>,
    /// 是否归档
    pub archived: bool,
    /// 是否精选
    pub featured: bool,
}

/// 开源项目详情 DTO
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProjectDetail {
    /// URL 标识
    pub slug: String,
    /// 项目名称
    pub name: String,
    /// 摘要
    pub summary: String,
    /// 渲染后的正文 HTML
    pub body_html: String,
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
    /// 是否归档
    pub archived: bool,
    /// 发布日期
    pub published_at: String,
    /// 更新日期
    pub updated_at: String,
    /// 是否精选
    pub featured: bool,
}

/// 主页聚合数据
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct HomeContent {
    /// 站点资料
    pub site: SiteProfileDto,
    /// 最新文章
    pub articles: Vec<ArticleSummary>,
    /// 精选作品
    pub portfolio: Vec<PortfolioSummary>,
    /// 精选开源项目
    pub projects: Vec<ProjectSummary>,
}

/// 读取站点资料
#[server]
pub async fn get_site_profile() -> Result<SiteProfileDto, ServerFnError> {
    let pool = infra::context::pool().into_server_fn()?;
    let profile = infra::content::get_site_profile(&pool).await.into_server_fn()?;

    Ok(map_site(&profile))
}

/// 读取主页聚合数据
#[server]
pub async fn get_home_content() -> Result<HomeContent, ServerFnError> {
    let pool = infra::context::pool().into_server_fn()?;
    let now = time::OffsetDateTime::now_utc();
    let site = infra::content::get_site_profile(&pool).await.into_server_fn()?;
    let articles = infra::content::list_articles(&pool, now).await.into_server_fn()?;
    let portfolio = infra::content::list_featured_portfolio(&pool, now).await.into_server_fn()?;
    let projects = infra::content::list_featured_projects(&pool, now).await.into_server_fn()?;

    Ok(HomeContent {
        site: map_site(&site),
        articles: articles.iter().take(3).map(map_article_summary).collect(),
        portfolio: portfolio.iter().map(map_portfolio_summary).collect(),
        projects: projects.iter().map(map_project_summary).collect(),
    })
}

/// 读取文章列表
#[server]
pub async fn list_articles() -> Result<Vec<ArticleSummary>, ServerFnError> {
    let pool = infra::context::pool().into_server_fn()?;
    let now = time::OffsetDateTime::now_utc();
    let articles = infra::content::list_articles(&pool, now).await.into_server_fn()?;

    Ok(articles.iter().map(map_article_summary).collect())
}

/// 读取文章详情
#[server]
pub async fn get_article(slug: String) -> Result<Option<ArticleDetail>, ServerFnError> {
    let pool = infra::context::pool().into_server_fn()?;
    let now = time::OffsetDateTime::now_utc();
    let Some(article) =
        infra::content::get_article_by_slug(&pool, &slug, now).await.into_server_fn()?
    else {
        return Ok(None);
    };

    Ok(Some(ArticleDetail {
        slug: article.slug.clone(),
        title: article.title.clone(),
        summary: article.summary.clone(),
        body_html: infra::content::render_markdown(&article.body),
        tags: article.tags.clone(),
        published_at: published_date(article.published_at, article.updated_at),
        updated_at: domain::format_date(article.updated_at),
        featured: article.featured,
    }))
}

/// 读取文档目录
#[server]
pub async fn list_docs() -> Result<Vec<DocSection>, ServerFnError> {
    let pool = infra::context::pool().into_server_fn()?;
    let now = time::OffsetDateTime::now_utc();
    let docs = infra::content::list_docs(&pool, now).await.into_server_fn()?;

    Ok(map_doc_sections(&docs))
}

/// 读取文档详情与导航
#[server]
pub async fn get_doc(slug: String) -> Result<Option<DocPage>, ServerFnError> {
    let pool = infra::context::pool().into_server_fn()?;
    let now = time::OffsetDateTime::now_utc();
    let docs = infra::content::list_docs(&pool, now).await.into_server_fn()?;
    let Some(index) = docs.iter().position(|doc| doc.slug == slug) else {
        return Ok(None);
    };
    let doc = &docs[index];
    let prev = index.checked_sub(1).map(|i| &docs[i]);
    let next = docs.get(index + 1);

    Ok(Some(DocPage {
        doc: DocDetail {
            slug: doc.slug.clone(),
            title: doc.title.clone(),
            summary: doc.summary.clone(),
            body_html: infra::content::render_markdown(&doc.body),
            tags: doc.tags.clone(),
            section: doc.section.clone(),
            published_at: published_date(doc.published_at, doc.updated_at),
            updated_at: domain::format_date(doc.updated_at),
        },
        prev: prev.map(map_doc_link),
        next: next.map(map_doc_link),
        sections: map_doc_sections(&docs),
    }))
}

/// 读取作品集列表
#[server]
pub async fn list_portfolio() -> Result<Vec<PortfolioSummary>, ServerFnError> {
    let pool = infra::context::pool().into_server_fn()?;
    let now = time::OffsetDateTime::now_utc();
    let items = infra::content::list_portfolio(&pool, now).await.into_server_fn()?;

    Ok(items.iter().map(map_portfolio_summary).collect())
}

/// 读取作品详情
#[server]
pub async fn get_portfolio(slug: String) -> Result<Option<PortfolioDetail>, ServerFnError> {
    let pool = infra::context::pool().into_server_fn()?;
    let now = time::OffsetDateTime::now_utc();
    let Some(item) =
        infra::content::get_portfolio_by_slug(&pool, &slug, now).await.into_server_fn()?
    else {
        return Ok(None);
    };

    Ok(Some(PortfolioDetail {
        slug: item.slug.clone(),
        title: item.title.clone(),
        summary: item.summary.clone(),
        body_html: infra::content::render_markdown(&item.body),
        tags: item.tags.clone(),
        period: item.period.clone(),
        links: item.links.iter().map(map_link).collect(),
        published_at: published_date(item.published_at, item.updated_at),
        updated_at: domain::format_date(item.updated_at),
        featured: item.featured,
    }))
}

/// 读取开源项目列表
#[server]
pub async fn list_open_source() -> Result<Vec<ProjectSummary>, ServerFnError> {
    let pool = infra::context::pool().into_server_fn()?;
    let now = time::OffsetDateTime::now_utc();
    let projects = infra::content::list_projects(&pool, now).await.into_server_fn()?;

    Ok(projects.iter().map(map_project_summary).collect())
}

/// 读取开源项目详情
#[server]
pub async fn get_open_source(slug: String) -> Result<Option<ProjectDetail>, ServerFnError> {
    let pool = infra::context::pool().into_server_fn()?;
    let now = time::OffsetDateTime::now_utc();
    let Some(project) =
        infra::content::get_project_by_slug(&pool, &slug, now).await.into_server_fn()?
    else {
        return Ok(None);
    };

    Ok(Some(ProjectDetail {
        slug: project.slug.clone(),
        name: project.name.clone(),
        summary: project.summary.clone(),
        body_html: infra::content::render_markdown(&project.body),
        tags: project.tags.clone(),
        repo_url: project.repo_url.clone(),
        homepage_url: project.homepage_url.clone(),
        language: project.language.clone(),
        license: project.license.clone(),
        archived: project.archived,
        published_at: published_date(project.published_at, project.updated_at),
        updated_at: domain::format_date(project.updated_at),
        featured: project.featured,
    }))
}

#[cfg(feature = "ssr")]
fn published_date(
    published_at: Option<time::OffsetDateTime>,
    updated_at: time::OffsetDateTime,
) -> String {
    domain::format_date(published_at.unwrap_or(updated_at))
}

#[cfg(feature = "ssr")]
fn map_link(link: &domain::ExternalLink) -> ExternalLinkDto {
    ExternalLinkDto {
        label: link.label.clone(),
        url: link.url.clone(),
    }
}

#[cfg(feature = "ssr")]
fn map_site(site: &domain::SiteProfile) -> SiteProfileDto {
    SiteProfileDto {
        name: site.name.clone(),
        headline: site.headline.clone(),
        bio: site.bio.clone(),
        links: site.links.iter().map(map_link).collect(),
    }
}

#[cfg(feature = "ssr")]
fn map_article_summary(article: &domain::Article) -> ArticleSummary {
    ArticleSummary {
        slug: article.slug.clone(),
        title: article.title.clone(),
        summary: article.summary.clone(),
        tags: article.tags.clone(),
        published_at: published_date(article.published_at, article.updated_at),
    }
}

#[cfg(feature = "ssr")]
fn map_doc_summary(doc: &domain::Doc) -> DocSummary {
    DocSummary {
        slug: doc.slug.clone(),
        title: doc.title.clone(),
        summary: doc.summary.clone(),
        section: doc.section.clone(),
        order: doc.order,
        updated_at: domain::format_date(doc.updated_at),
    }
}

#[cfg(feature = "ssr")]
fn map_doc_link(doc: &domain::Doc) -> DocLink {
    DocLink {
        slug: doc.slug.clone(),
        title: doc.title.clone(),
    }
}

#[cfg(feature = "ssr")]
fn map_doc_sections(docs: &[domain::Doc]) -> Vec<DocSection> {
    let mut sections: Vec<DocSection> = Vec::new();
    for doc in docs {
        let summary = map_doc_summary(doc);
        match sections.last_mut() {
            Some(section) if section.title == summary.section => section.docs.push(summary),
            _ => sections.push(DocSection {
                title: summary.section.clone(),
                docs: vec![summary],
            }),
        }
    }

    sections
}

#[cfg(feature = "ssr")]
fn map_portfolio_summary(item: &domain::PortfolioItem) -> PortfolioSummary {
    PortfolioSummary {
        slug: item.slug.clone(),
        title: item.title.clone(),
        summary: item.summary.clone(),
        tags: item.tags.clone(),
        period: item.period.clone(),
        published_at: published_date(item.published_at, item.updated_at),
        featured: item.featured,
    }
}

#[cfg(feature = "ssr")]
fn map_project_summary(project: &domain::OpenSourceProject) -> ProjectSummary {
    ProjectSummary {
        slug: project.slug.clone(),
        name: project.name.clone(),
        summary: project.summary.clone(),
        tags: project.tags.clone(),
        published_at: published_date(project.published_at, project.updated_at),
        language: project.language.clone(),
        license: project.license.clone(),
        archived: project.archived,
        featured: project.featured,
    }
}
