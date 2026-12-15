//! 旧内容文件加载与一次性数据库导入。

use std::{
    collections::HashSet,
    fs,
    path::{Path, PathBuf},
};

use domain::{
    Article, Doc, DomainError, ExternalLink, OpenSourceProject, PortfolioItem, SiteProfile,
    validate_required, validate_slug,
};
use serde::{Deserialize, de::DeserializeOwned};
use time::{OffsetDateTime, format_description::well_known::Rfc3339};

use crate::error::AppError;

use super::repository;

/// 一次性导入结果
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ImportOutcome {
    /// 数据库已有内容，未导入
    Skipped,
    /// 已导入全部内容
    Imported {
        articles: usize,
        docs: usize,
        portfolio: usize,
        projects: usize,
    },
}

/// 从旧内容目录加载并导入数据库；仅在内容库为空时执行
pub async fn import_legacy_content(
    pool: &sqlx::SqlitePool,
    root: &Path,
) -> Result<ImportOutcome, AppError> {
    if repository::has_any_content(pool).await? {
        return Ok(ImportOutcome::Skipped);
    }

    let seed = ContentSeed::load(root)?;
    let outcome = ImportOutcome::Imported {
        articles: seed.articles.len(),
        docs: seed.docs.len(),
        portfolio: seed.portfolio.len(),
        projects: seed.projects.len(),
    };
    repository::import_seed(pool, &seed).await?;

    Ok(outcome)
}

/// 从文件加载并校验后的内容集合
#[derive(Debug, Clone)]
pub(super) struct ContentSeed {
    pub(super) site: SiteProfile,
    pub(super) articles: Vec<Article>,
    pub(super) docs: Vec<Doc>,
    pub(super) portfolio: Vec<PortfolioItem>,
    pub(super) projects: Vec<OpenSourceProject>,
}

impl ContentSeed {
    /// 从内容根目录加载并校验全部内容
    pub(super) fn load(root: &Path) -> Result<Self, AppError> {
        // 1) 加载站点资料
        let site = load_site(&root.join("site.toml"))?;

        // 2) 加载各内容集合并按公开展示顺序排序
        let mut articles = load_articles(&root.join("articles"))?;
        articles.sort_by(|left, right| {
            right
                .published_at
                .cmp(&left.published_at)
                .then_with(|| right.updated_at.cmp(&left.updated_at))
                .then_with(|| left.slug.cmp(&right.slug))
        });

        let mut docs = load_docs(&root.join("docs"))?;
        docs.sort_by(|left, right| {
            left.section_order
                .cmp(&right.section_order)
                .then_with(|| left.section.cmp(&right.section))
                .then_with(|| left.order.cmp(&right.order))
                .then_with(|| left.title.cmp(&right.title))
        });

        let mut portfolio = load_portfolio(&root.join("portfolio"))?;
        portfolio.sort_by(|left, right| {
            left.order
                .cmp(&right.order)
                .then_with(|| right.published_at.cmp(&left.published_at))
                .then_with(|| left.slug.cmp(&right.slug))
        });

        let mut projects = load_projects(&root.join("open-source"))?;
        projects.sort_by(|left, right| {
            left.order
                .cmp(&right.order)
                .then_with(|| right.published_at.cmp(&left.published_at))
                .then_with(|| left.slug.cmp(&right.slug))
        });

        Ok(Self {
            site,
            articles,
            docs,
            portfolio,
            projects,
        })
    }
}

#[derive(Debug, Clone)]
struct LoadedMarkdown {
    slug: String,
    frontmatter: String,
    body: String,
    path: PathBuf,
}

fn load_site(path: &Path) -> Result<SiteProfile, AppError> {
    let raw = fs::read_to_string(path)
        .map_err(|error| AppError::Content(format!("读取 {} 失败：{error}", path.display())))?;
    let file: SiteFile = toml::from_str(&raw)
        .map_err(|error| AppError::Content(format!("解析 {} 失败：{error}", path.display())))?;

    validate_field(path, validate_required("name", &file.name))?;
    validate_field(path, validate_required("headline", &file.headline))?;
    validate_field(path, validate_required("bio", &file.bio))?;
    let links = map_links(file.links, path)?;

    Ok(SiteProfile {
        name: file.name.trim().to_string(),
        headline: file.headline.trim().to_string(),
        bio: file.bio.trim().to_string(),
        links,
    })
}

fn load_articles(dir: &Path) -> Result<Vec<Article>, AppError> {
    let mut articles = Vec::new();
    for loaded in read_markdown_dir(dir)? {
        let file: ArticleFile = parse_frontmatter(&loaded)?;
        validate_field(&loaded.path, validate_required("title", &file.title))?;
        validate_field(&loaded.path, validate_required("summary", &file.summary))?;
        validate_field(&loaded.path, validate_required("body", &loaded.body))?;

        articles.push(Article {
            id: 0,
            slug: loaded.slug.clone(),
            title: file.title.trim().to_string(),
            summary: file.summary.trim().to_string(),
            body: loaded.body.trim_matches(['\r', '\n']).to_string(),
            tags: normalize_tags(file.tags, &loaded.path)?,
            published_at: parse_published_at(file.published_at.as_deref(), &loaded.path)?,
            updated_at: parse_required_datetime("updated_at", &file.updated_at, &loaded.path)?,
            featured: file.featured,
            order: file.order,
        });
    }

    Ok(articles)
}

fn load_docs(dir: &Path) -> Result<Vec<Doc>, AppError> {
    let mut docs = Vec::new();
    for loaded in read_markdown_dir(dir)? {
        let file: DocFile = parse_frontmatter(&loaded)?;
        validate_field(&loaded.path, validate_required("title", &file.title))?;
        validate_field(&loaded.path, validate_required("summary", &file.summary))?;
        validate_field(&loaded.path, validate_required("section", &file.section))?;
        validate_field(&loaded.path, validate_required("body", &loaded.body))?;

        docs.push(Doc {
            id: 0,
            slug: loaded.slug.clone(),
            title: file.title.trim().to_string(),
            summary: file.summary.trim().to_string(),
            body: loaded.body.trim_matches(['\r', '\n']).to_string(),
            tags: normalize_tags(file.tags, &loaded.path)?,
            section: file.section.trim().to_string(),
            section_order: file.section_order,
            order: file.order,
            published_at: parse_published_at(file.published_at.as_deref(), &loaded.path)?,
            updated_at: parse_required_datetime("updated_at", &file.updated_at, &loaded.path)?,
        });
    }

    Ok(docs)
}

fn load_portfolio(dir: &Path) -> Result<Vec<PortfolioItem>, AppError> {
    let mut items = Vec::new();
    for loaded in read_markdown_dir(dir)? {
        let file: PortfolioFile = parse_frontmatter(&loaded)?;
        validate_field(&loaded.path, validate_required("title", &file.title))?;
        validate_field(&loaded.path, validate_required("summary", &file.summary))?;
        validate_field(&loaded.path, validate_required("body", &loaded.body))?;

        items.push(PortfolioItem {
            id: 0,
            slug: loaded.slug.clone(),
            title: file.title.trim().to_string(),
            summary: file.summary.trim().to_string(),
            body: loaded.body.trim_matches(['\r', '\n']).to_string(),
            tags: normalize_tags(file.tags, &loaded.path)?,
            period: normalize_optional(file.period),
            links: map_links(file.links, &loaded.path)?,
            published_at: parse_published_at(file.published_at.as_deref(), &loaded.path)?,
            updated_at: parse_required_datetime("updated_at", &file.updated_at, &loaded.path)?,
            featured: file.featured,
            order: file.order,
        });
    }

    Ok(items)
}

fn load_projects(dir: &Path) -> Result<Vec<OpenSourceProject>, AppError> {
    let mut projects = Vec::new();
    for loaded in read_markdown_dir(dir)? {
        let file: ProjectFile = parse_frontmatter(&loaded)?;
        validate_field(&loaded.path, validate_required("name", &file.name))?;
        validate_field(&loaded.path, validate_required("summary", &file.summary))?;
        let repo_url = file.repo_url.trim().to_string();
        validate_field(&loaded.path, validate_required("repo_url", &repo_url))?;
        validate_field(&loaded.path, validate_required("body", &loaded.body))?;
        validate_field(
            &loaded.path,
            ExternalLink {
                label: "repo_url".to_string(),
                url: repo_url.clone(),
            }
            .validate(),
        )?;

        let homepage_url = normalize_optional(file.homepage_url);
        if let Some(homepage_url) = &homepage_url {
            validate_field(
                &loaded.path,
                ExternalLink {
                    label: "homepage_url".to_string(),
                    url: homepage_url.clone(),
                }
                .validate(),
            )?;
        }

        projects.push(OpenSourceProject {
            id: 0,
            slug: loaded.slug.clone(),
            name: file.name.trim().to_string(),
            summary: file.summary.trim().to_string(),
            body: loaded.body.trim_matches(['\r', '\n']).to_string(),
            tags: normalize_tags(file.tags, &loaded.path)?,
            repo_url,
            homepage_url,
            language: normalize_optional(file.language),
            license: normalize_optional(file.license),
            archived: file.archived,
            published_at: parse_published_at(file.published_at.as_deref(), &loaded.path)?,
            updated_at: parse_required_datetime("updated_at", &file.updated_at, &loaded.path)?,
            featured: file.featured,
            order: file.order,
        });
    }

    Ok(projects)
}

fn read_markdown_dir(dir: &Path) -> Result<Vec<LoadedMarkdown>, AppError> {
    let entries = fs::read_dir(dir).map_err(|error| {
        AppError::Content(format!("读取内容目录 {} 失败：{error}", dir.display()))
    })?;

    let mut paths = Vec::new();
    for entry in entries {
        let path = entry
            .map_err(|error| {
                AppError::Content(format!("读取内容目录 {} 失败：{error}", dir.display()))
            })?
            .path();
        if path.is_file() && path.extension().is_some_and(|ext| ext == "md") {
            paths.push(path);
        }
    }
    paths.sort();

    let mut slugs = HashSet::new();
    let mut loaded = Vec::new();
    for path in paths {
        let raw = fs::read_to_string(&path)
            .map_err(|error| AppError::Content(format!("读取 {} 失败：{error}", path.display())))?;
        let file_name = path.file_name().and_then(|name| name.to_str()).unwrap_or_default();
        let slug = file_name.strip_suffix(".md").unwrap_or(file_name);
        validate_field(&path, validate_slug(slug))?;

        if !slugs.insert(slug.to_string()) {
            return Err(AppError::Content(format!("{}：slug 重复：{slug}", path.display())));
        }

        let (frontmatter, body) = split_frontmatter(&raw)
            .map_err(|message| AppError::Content(format!("{}：{message}", path.display())))?;

        loaded.push(LoadedMarkdown {
            slug: slug.to_string(),
            frontmatter: frontmatter.to_string(),
            body: body.to_string(),
            path,
        });
    }

    Ok(loaded)
}

fn split_frontmatter(raw: &str) -> Result<(&str, &str), String> {
    let raw = raw.strip_prefix('\u{feff}').unwrap_or(raw);
    let mut front_start = None;
    let mut front_end = None;
    let mut body_start = 0;
    let mut offset = 0;

    for line in raw.split_inclusive('\n') {
        let content = line.trim_end_matches(['\r', '\n']);
        if front_start.is_none() {
            if content.trim() != "---" {
                return Err("文件必须以 --- 开头的 frontmatter".to_string());
            }
            front_start = Some(offset + line.len());
        } else if content.trim() == "---" {
            front_end = Some(offset);
            body_start = offset + line.len();
            break;
        }
        offset += line.len();
    }

    let front_start = front_start.ok_or_else(|| "缺少 frontmatter".to_string())?;
    let front_end = front_end.ok_or_else(|| "frontmatter 缺少结束分隔符 ---".to_string())?;

    Ok((&raw[front_start..front_end], &raw[body_start..]))
}

fn parse_frontmatter<T: DeserializeOwned>(loaded: &LoadedMarkdown) -> Result<T, AppError> {
    toml::from_str(&loaded.frontmatter)
        .map_err(|error| AppError::Content(format!("解析 {} 失败：{error}", loaded.path.display())))
}

fn parse_published_at(
    value: Option<&str>,
    path: &Path,
) -> Result<Option<OffsetDateTime>, AppError> {
    let Some(value) = value.map(str::trim).filter(|value| !value.is_empty()) else {
        return Ok(None);
    };

    let parsed = OffsetDateTime::parse(value, &Rfc3339).map_err(|error| {
        AppError::Content(format!("{}：published_at 需为 RFC3339 时间：{error}", path.display()))
    })?;

    Ok(Some(parsed))
}

fn parse_required_datetime(
    field: &str,
    value: &str,
    path: &Path,
) -> Result<OffsetDateTime, AppError> {
    let value = value.trim();
    if value.is_empty() {
        return Err(AppError::Content(format!("{}：{field} 不能为空", path.display())));
    }

    OffsetDateTime::parse(value, &Rfc3339).map_err(|error| {
        AppError::Content(format!("{}：{field} 需为 RFC3339 时间：{error}", path.display()))
    })
}

fn normalize_tags(tags: Vec<String>, path: &Path) -> Result<Vec<String>, AppError> {
    let mut normalized = Vec::with_capacity(tags.len());
    for tag in tags {
        let tag = tag.trim().to_string();
        if tag.is_empty() {
            return Err(AppError::Content(format!("{}：标签不能为空", path.display())));
        }
        normalized.push(tag);
    }

    Ok(normalized)
}

fn normalize_optional(value: Option<String>) -> Option<String> {
    value.map(|value| value.trim().to_string()).filter(|value| !value.is_empty())
}

fn map_links(links: Vec<LinkFile>, path: &Path) -> Result<Vec<ExternalLink>, AppError> {
    links
        .into_iter()
        .map(|link| {
            let link = ExternalLink {
                label: link.label.trim().to_string(),
                url: link.url.trim().to_string(),
            };
            validate_field(path, link.validate())?;
            Ok(link)
        })
        .collect()
}

fn validate_field(path: &Path, result: Result<(), DomainError>) -> Result<(), AppError> {
    result.map_err(|error| AppError::Content(format!("{}：{error}", path.display())))
}

#[derive(Debug, Deserialize)]
struct SiteFile {
    name: String,
    headline: String,
    bio: String,
    #[serde(default)]
    links: Vec<LinkFile>,
}

#[derive(Debug, Deserialize)]
struct LinkFile {
    label: String,
    url: String,
}

#[derive(Debug, Deserialize)]
struct ArticleFile {
    title: String,
    summary: String,
    #[serde(default)]
    published_at: Option<String>,
    updated_at: String,
    #[serde(default)]
    tags: Vec<String>,
    #[serde(default)]
    featured: bool,
    #[serde(default)]
    order: i32,
}

#[derive(Debug, Deserialize)]
struct DocFile {
    title: String,
    summary: String,
    section: String,
    #[serde(default)]
    section_order: i32,
    #[serde(default)]
    order: i32,
    #[serde(default)]
    published_at: Option<String>,
    updated_at: String,
    #[serde(default)]
    tags: Vec<String>,
}

#[derive(Debug, Deserialize)]
struct PortfolioFile {
    title: String,
    summary: String,
    #[serde(default)]
    period: Option<String>,
    #[serde(default)]
    links: Vec<LinkFile>,
    #[serde(default)]
    published_at: Option<String>,
    updated_at: String,
    #[serde(default)]
    tags: Vec<String>,
    #[serde(default)]
    featured: bool,
    #[serde(default)]
    order: i32,
}

#[derive(Debug, Deserialize)]
struct ProjectFile {
    name: String,
    summary: String,
    repo_url: String,
    #[serde(default)]
    homepage_url: Option<String>,
    #[serde(default)]
    language: Option<String>,
    #[serde(default)]
    license: Option<String>,
    #[serde(default)]
    published_at: Option<String>,
    updated_at: String,
    #[serde(default)]
    tags: Vec<String>,
    #[serde(default)]
    archived: bool,
    #[serde(default)]
    featured: bool,
    #[serde(default)]
    order: i32,
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Fixture {
        root: PathBuf,
    }

    impl Fixture {
        fn new() -> Self {
            let root =
                std::env::temp_dir().join(format!("trifingzw-content-{}", uuid::Uuid::new_v4()));
            fs::create_dir_all(root.join("articles")).unwrap();
            fs::create_dir_all(root.join("docs")).unwrap();
            fs::create_dir_all(root.join("portfolio")).unwrap();
            fs::create_dir_all(root.join("open-source")).unwrap();
            fs::write(
                root.join("site.toml"),
                "name = \"TrifingZW\"\nheadline = \"headline\"\nbio = \"bio\"\n",
            )
            .unwrap();
            Self {
                root,
            }
        }

        fn write(&self, relative: &str, content: &str) {
            fs::write(self.root.join(relative), content).unwrap();
        }
    }

    impl Drop for Fixture {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.root);
        }
    }

    fn article_file(title: &str, published_at: &str) -> String {
        format!(
            "---\ntitle = \"{title}\"\nsummary = \"summary\"\npublished_at = \"{published_at}\"\nupdated_at = \"{published_at}\"\ntags = [\"Rust\"]\n---\n\n# 正文\n"
        )
    }

    #[test]
    fn loads_filters_and_sorts_content() {
        let fixture = Fixture::new();
        fixture.write("articles/first.md", &article_file("第一篇", "2026-01-01T00:00:00Z"));
        fixture.write("articles/future.md", &article_file("未来", "2999-01-01T00:00:00Z"));
        fixture.write("articles/draft.md", "---\ntitle = \"草稿\"\nsummary = \"summary\"\nupdated_at = \"2026-01-01T00:00:00Z\"\n---\n\n正文\n");
        fixture.write(
            "docs/intro.md",
            "---\ntitle = \"介绍\"\nsummary = \"summary\"\nsection = \"指南\"\nsection_order = 1\norder = 1\npublished_at = \"2026-01-01T00:00:00Z\"\nupdated_at = \"2026-01-01T00:00:00Z\"\n---\n\n正文\n",
        );
        fixture.write(
            "docs/setup.md",
            "---\ntitle = \"安装\"\nsummary = \"summary\"\nsection = \"指南\"\nsection_order = 1\norder = 2\npublished_at = \"2026-01-01T00:00:00Z\"\nupdated_at = \"2026-01-01T00:00:00Z\"\n---\n\n正文\n",
        );

        let seed = ContentSeed::load(&fixture.root).unwrap();
        let now = OffsetDateTime::parse("2026-06-01T00:00:00Z", &Rfc3339).unwrap();

        let articles: Vec<_> = seed.articles.iter().filter(|item| item.is_visible(now)).collect();
        assert_eq!(articles.len(), 1);
        assert_eq!(articles[0].slug, "first");
        assert!(!seed.articles.iter().any(|item| item.slug == "future" && item.is_visible(now)));
        assert!(!seed.articles.iter().any(|item| item.slug == "draft" && item.is_visible(now)));

        let docs: Vec<_> = seed.docs.iter().filter(|item| item.is_visible(now)).collect();
        assert_eq!(docs.len(), 2);
        assert_eq!(docs[0].slug, "intro");
        assert_eq!(docs[1].slug, "setup");
    }

    #[test]
    fn preserves_body_indentation() {
        let fixture = Fixture::new();
        fixture.write(
            "articles/code.md",
            "---\ntitle = \"代码\"\nsummary = \"摘要\"\nupdated_at = \"2026-01-01T00:00:00Z\"\n---\n\n    let value = 1;\n\n正文\n",
        );

        let seed = ContentSeed::load(&fixture.root).unwrap();
        assert!(seed.articles[0].body.starts_with("    let value = 1;"));
    }

    #[test]
    fn rejects_invalid_slug() {
        let fixture = Fixture::new();
        fixture.write("articles/Bad.md", &article_file("标题", "2026-01-01T00:00:00Z"));

        let error = ContentSeed::load(&fixture.root).unwrap_err().to_string();
        assert!(error.contains("slug"));
    }

    #[test]
    fn rejects_missing_frontmatter() {
        let fixture = Fixture::new();
        fixture.write("articles/plain.md", "# 没有 frontmatter\n");

        let error = ContentSeed::load(&fixture.root).unwrap_err().to_string();
        assert!(error.contains("frontmatter"));
    }

    #[test]
    fn rejects_unclosed_frontmatter() {
        let fixture = Fixture::new();
        fixture.write(
            "articles/unclosed.md",
            "---\ntitle = \"标题\"\nsummary = \"summary\"\nupdated_at = \"2026-01-01T00:00:00Z\"\n",
        );

        let error = ContentSeed::load(&fixture.root).unwrap_err().to_string();
        assert!(error.contains("结束分隔符"));
    }

    #[test]
    fn trims_optional_project_fields_and_urls() {
        let fixture = Fixture::new();
        fixture.write(
            "open-source/tool.md",
            "---\nname = \"工具\"\nsummary = \"summary\"\nrepo_url = \"  https://example.com/repo  \"\nhomepage_url = \"   \"\nlanguage = \"  Rust  \"\npublished_at = \"2026-01-01T00:00:00Z\"\nupdated_at = \"2026-01-01T00:00:00Z\"\n---\n\n正文\n",
        );

        let seed = ContentSeed::load(&fixture.root).unwrap();
        let project = seed.projects.iter().find(|item| item.slug == "tool").unwrap();

        assert_eq!(project.repo_url, "https://example.com/repo");
        assert!(project.homepage_url.is_none());
        assert_eq!(project.language.as_deref(), Some("Rust"));
    }

    #[test]
    fn rejects_invalid_links() {
        let fixture = Fixture::new();
        fixture.write(
            "portfolio/app.md",
            "---\ntitle = \"作品\"\nsummary = \"summary\"\nupdated_at = \"2026-01-01T00:00:00Z\"\nlinks = [{ label = \"站点\", url = \"javascript:alert(1)\" }]\n---\n\n正文\n",
        );

        let error = ContentSeed::load(&fixture.root).unwrap_err().to_string();
        assert!(error.contains("http/https"));
    }
}
