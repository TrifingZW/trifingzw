//! 内容数据库仓储。

use domain::{
    Article, Doc, DomainError, ExternalLink, OpenSourceProject, PortfolioItem, SiteProfile,
};
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use sqlx::{FromRow, SqliteConnection, SqlitePool};
use time::{OffsetDateTime, UtcOffset, format_description::well_known::Rfc3339};

use super::import::ContentSeed;
use crate::error::AppError;

/// 是否存在任意内容或站点资料
pub(super) async fn has_any_content(pool: &SqlitePool) -> Result<bool, AppError> {
    let count: i64 = sqlx::query_scalar(
        "SELECT (SELECT COUNT(*) FROM articles) \
         + (SELECT COUNT(*) FROM docs) \
         + (SELECT COUNT(*) FROM portfolio_items) \
         + (SELECT COUNT(*) FROM open_source_projects) \
         + (SELECT COUNT(*) FROM site_profile)",
    )
    .fetch_one(pool)
    .await?;

    Ok(count > 0)
}

/// 在单事务中写入导入内容
pub(super) async fn import_seed(pool: &SqlitePool, seed: &ContentSeed) -> Result<(), AppError> {
    let now = OffsetDateTime::now_utc();
    let mut tx = pool.begin().await?;

    for article in &seed.articles {
        insert_article(&mut tx, article, now).await?;
    }
    for doc in &seed.docs {
        insert_doc(&mut tx, doc, now).await?;
    }
    for item in &seed.portfolio {
        insert_portfolio_item(&mut tx, item, now).await?;
    }
    for project in &seed.projects {
        insert_project(&mut tx, project, now).await?;
    }
    save_site_profile_in(&mut tx, &seed.site, now).await?;

    tx.commit().await?;

    Ok(())
}

/// 公开文章列表
pub async fn list_articles(
    pool: &SqlitePool,
    now: OffsetDateTime,
) -> Result<Vec<Article>, AppError> {
    let rows = sqlx::query_as::<_, ArticleRow>(
        "SELECT id, slug, title, summary, body, tags_json, published_at, updated_at, featured, sort_order \
         FROM articles WHERE published_at IS NOT NULL",
    )
    .fetch_all(pool)
    .await?;

    let mut items: Vec<Article> =
        rows.into_iter().map(ArticleRow::into_domain).collect::<Result<_, _>>()?;
    items.retain(|item| item.is_visible(now));
    sort_articles(&mut items);

    Ok(items)
}

/// 按 slug 查询公开文章
pub async fn get_article_by_slug(
    pool: &SqlitePool,
    slug: &str,
    now: OffsetDateTime,
) -> Result<Option<Article>, AppError> {
    let row = sqlx::query_as::<_, ArticleRow>(
        "SELECT id, slug, title, summary, body, tags_json, published_at, updated_at, featured, sort_order \
         FROM articles WHERE slug = ?",
    )
    .bind(slug)
    .fetch_optional(pool)
    .await?;

    Ok(row.map(ArticleRow::into_domain).transpose()?.filter(|item| item.is_visible(now)))
}

/// 公开文档列表
pub async fn list_docs(pool: &SqlitePool, now: OffsetDateTime) -> Result<Vec<Doc>, AppError> {
    let rows = sqlx::query_as::<_, DocRow>(
        "SELECT id, slug, title, summary, body, tags_json, section, section_order, sort_order, published_at, updated_at \
         FROM docs WHERE published_at IS NOT NULL",
    )
    .fetch_all(pool)
    .await?;

    let mut items: Vec<Doc> =
        rows.into_iter().map(DocRow::into_domain).collect::<Result<_, _>>()?;
    items.retain(|item| item.is_visible(now));
    sort_docs(&mut items);

    Ok(items)
}

/// 按 slug 查询公开文档
pub async fn get_doc_by_slug(
    pool: &SqlitePool,
    slug: &str,
    now: OffsetDateTime,
) -> Result<Option<Doc>, AppError> {
    let row = sqlx::query_as::<_, DocRow>(
        "SELECT id, slug, title, summary, body, tags_json, section, section_order, sort_order, published_at, updated_at \
         FROM docs WHERE slug = ?",
    )
    .bind(slug)
    .fetch_optional(pool)
    .await?;

    Ok(row.map(DocRow::into_domain).transpose()?.filter(|item| item.is_visible(now)))
}

/// 公开作品集列表
pub async fn list_portfolio(
    pool: &SqlitePool,
    now: OffsetDateTime,
) -> Result<Vec<PortfolioItem>, AppError> {
    query_portfolio(pool, now, false).await
}

/// 公开精选作品集
pub async fn list_featured_portfolio(
    pool: &SqlitePool,
    now: OffsetDateTime,
) -> Result<Vec<PortfolioItem>, AppError> {
    query_portfolio(pool, now, true).await
}

async fn query_portfolio(
    pool: &SqlitePool,
    now: OffsetDateTime,
    featured_only: bool,
) -> Result<Vec<PortfolioItem>, AppError> {
    let sql = if featured_only {
        "SELECT id, slug, title, summary, body, tags_json, period, links_json, published_at, updated_at, featured, sort_order \
         FROM portfolio_items WHERE published_at IS NOT NULL AND featured = 1"
    } else {
        "SELECT id, slug, title, summary, body, tags_json, period, links_json, published_at, updated_at, featured, sort_order \
         FROM portfolio_items WHERE published_at IS NOT NULL"
    };

    let rows = sqlx::query_as::<_, PortfolioRow>(sql).fetch_all(pool).await?;
    let mut items: Vec<PortfolioItem> =
        rows.into_iter().map(PortfolioRow::into_domain).collect::<Result<_, _>>()?;
    items.retain(|item| item.is_visible(now));
    sort_portfolio(&mut items);

    Ok(items)
}

/// 按 slug 查询公开作品
pub async fn get_portfolio_by_slug(
    pool: &SqlitePool,
    slug: &str,
    now: OffsetDateTime,
) -> Result<Option<PortfolioItem>, AppError> {
    let row = sqlx::query_as::<_, PortfolioRow>(
        "SELECT id, slug, title, summary, body, tags_json, period, links_json, published_at, updated_at, featured, sort_order \
         FROM portfolio_items WHERE slug = ?",
    )
    .bind(slug)
    .fetch_optional(pool)
    .await?;

    Ok(row.map(PortfolioRow::into_domain).transpose()?.filter(|item| item.is_visible(now)))
}

/// 公开开源项目列表
pub async fn list_projects(
    pool: &SqlitePool,
    now: OffsetDateTime,
) -> Result<Vec<OpenSourceProject>, AppError> {
    query_projects(pool, now, false).await
}

/// 公开精选开源项目
pub async fn list_featured_projects(
    pool: &SqlitePool,
    now: OffsetDateTime,
) -> Result<Vec<OpenSourceProject>, AppError> {
    query_projects(pool, now, true).await
}

async fn query_projects(
    pool: &SqlitePool,
    now: OffsetDateTime,
    featured_only: bool,
) -> Result<Vec<OpenSourceProject>, AppError> {
    let sql = if featured_only {
        "SELECT id, slug, name, summary, body, tags_json, repo_url, homepage_url, language, license, archived, featured, sort_order, published_at, updated_at \
         FROM open_source_projects WHERE published_at IS NOT NULL AND featured = 1"
    } else {
        "SELECT id, slug, name, summary, body, tags_json, repo_url, homepage_url, language, license, archived, featured, sort_order, published_at, updated_at \
         FROM open_source_projects WHERE published_at IS NOT NULL"
    };

    let rows = sqlx::query_as::<_, ProjectRow>(sql).fetch_all(pool).await?;
    let mut items: Vec<OpenSourceProject> =
        rows.into_iter().map(ProjectRow::into_domain).collect::<Result<_, _>>()?;
    items.retain(|item| item.is_visible(now));
    sort_projects(&mut items);

    Ok(items)
}

/// 按 slug 查询公开开源项目
pub async fn get_project_by_slug(
    pool: &SqlitePool,
    slug: &str,
    now: OffsetDateTime,
) -> Result<Option<OpenSourceProject>, AppError> {
    let row = sqlx::query_as::<_, ProjectRow>(
        "SELECT id, slug, name, summary, body, tags_json, repo_url, homepage_url, language, license, archived, featured, sort_order, published_at, updated_at \
         FROM open_source_projects WHERE slug = ?",
    )
    .bind(slug)
    .fetch_optional(pool)
    .await?;

    Ok(row.map(ProjectRow::into_domain).transpose()?.filter(|item| item.is_visible(now)))
}

/// 读取站点资料；未初始化时返回错误
pub async fn get_site_profile(pool: &SqlitePool) -> Result<SiteProfile, AppError> {
    get_optional_site_profile(pool)
        .await?
        .ok_or_else(|| AppError::Internal("站点资料未初始化".to_string()))
}

/// 读取可选站点资料
pub async fn get_optional_site_profile(pool: &SqlitePool) -> Result<Option<SiteProfile>, AppError> {
    let row = sqlx::query_as::<_, SiteProfileRow>(
        "SELECT name, headline, bio, links_json FROM site_profile WHERE id = 1",
    )
    .fetch_optional(pool)
    .await?;

    row.map(SiteProfileRow::into_domain).transpose()
}

/// 保存站点资料
pub async fn save_site_profile(
    pool: &SqlitePool,
    profile: &SiteProfile,
    now: OffsetDateTime,
) -> Result<SiteProfile, AppError> {
    let mut conn = pool.acquire().await?;
    save_site_profile_in(&mut conn, profile, now).await?;
    Ok(profile.clone())
}

async fn save_site_profile_in(
    conn: &mut SqliteConnection,
    profile: &SiteProfile,
    now: OffsetDateTime,
) -> Result<(), AppError> {
    let links = encode_links(&profile.links)?;
    let updated_at = encode_datetime(now)?;
    sqlx::query(
        "INSERT INTO site_profile (id, name, headline, bio, links_json, updated_at) \
         VALUES (1, ?, ?, ?, ?, ?) \
         ON CONFLICT(id) DO UPDATE SET \
             name = excluded.name, headline = excluded.headline, bio = excluded.bio, \
             links_json = excluded.links_json, updated_at = excluded.updated_at",
    )
    .bind(&profile.name)
    .bind(&profile.headline)
    .bind(&profile.bio)
    .bind(links)
    .bind(updated_at)
    .execute(conn)
    .await?;

    Ok(())
}

/// 管理端文章列表，包含草稿
pub async fn admin_list_articles(pool: &SqlitePool) -> Result<Vec<Article>, AppError> {
    let rows = sqlx::query_as::<_, ArticleRow>(
        "SELECT id, slug, title, summary, body, tags_json, published_at, updated_at, featured, sort_order \
         FROM articles",
    )
    .fetch_all(pool)
    .await?;

    let mut items: Vec<Article> =
        rows.into_iter().map(ArticleRow::into_domain).collect::<Result<_, _>>()?;
    items.sort_by(|left, right| {
        right.updated_at.cmp(&left.updated_at).then_with(|| right.id.cmp(&left.id))
    });

    Ok(items)
}

/// 管理端按 id 读取文章
pub async fn get_article_by_id(pool: &SqlitePool, id: i64) -> Result<Option<Article>, AppError> {
    let row = sqlx::query_as::<_, ArticleRow>(
        "SELECT id, slug, title, summary, body, tags_json, published_at, updated_at, featured, sort_order \
         FROM articles WHERE id = ?",
    )
    .bind(id)
    .fetch_optional(pool)
    .await?;

    row.map(ArticleRow::into_domain).transpose()
}

/// 创建文章
pub async fn create_article(pool: &SqlitePool, article: &Article) -> Result<Article, AppError> {
    let mut conn = pool.acquire().await?;
    let id = insert_article(&mut conn, article, article.updated_at).await?;

    Ok(Article {
        id,
        ..article.clone()
    })
}

async fn insert_article(
    conn: &mut SqliteConnection,
    article: &Article,
    created_at: OffsetDateTime,
) -> Result<i64, AppError> {
    let result = sqlx::query(
        "INSERT INTO articles \
         (slug, title, summary, body, tags_json, published_at, created_at, updated_at, featured, sort_order) \
         VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
    )
    .bind(&article.slug)
    .bind(&article.title)
    .bind(&article.summary)
    .bind(&article.body)
    .bind(encode_tags(&article.tags)?)
    .bind(encode_optional_datetime(article.published_at)?)
    .bind(encode_datetime(created_at)?)
    .bind(encode_datetime(article.updated_at)?)
    .bind(i64::from(article.featured))
    .bind(article.order)
    .execute(conn)
    .await
    .map_err(map_write_error)?;

    Ok(result.last_insert_rowid())
}

/// 更新文章；不存在时返回 None
pub async fn update_article(
    pool: &SqlitePool,
    id: i64,
    article: &Article,
) -> Result<Option<Article>, AppError> {
    let result = sqlx::query(
        "UPDATE articles SET \
         slug = ?, title = ?, summary = ?, body = ?, tags_json = ?, published_at = ?, \
         updated_at = ?, featured = ?, sort_order = ? WHERE id = ?",
    )
    .bind(&article.slug)
    .bind(&article.title)
    .bind(&article.summary)
    .bind(&article.body)
    .bind(encode_tags(&article.tags)?)
    .bind(encode_optional_datetime(article.published_at)?)
    .bind(encode_datetime(article.updated_at)?)
    .bind(i64::from(article.featured))
    .bind(article.order)
    .bind(id)
    .execute(pool)
    .await
    .map_err(map_write_error)?;

    if result.rows_affected() == 0 {
        return Ok(None);
    }

    Ok(Some(Article {
        id,
        ..article.clone()
    }))
}

/// 删除文章
pub async fn delete_article(pool: &SqlitePool, id: i64) -> Result<bool, AppError> {
    let result = sqlx::query("DELETE FROM articles WHERE id = ?").bind(id).execute(pool).await?;

    Ok(result.rows_affected() > 0)
}

/// 管理端文档列表
pub async fn admin_list_docs(pool: &SqlitePool) -> Result<Vec<Doc>, AppError> {
    let rows = sqlx::query_as::<_, DocRow>(
        "SELECT id, slug, title, summary, body, tags_json, section, section_order, sort_order, published_at, updated_at \
         FROM docs",
    )
    .fetch_all(pool)
    .await?;

    let mut items: Vec<Doc> =
        rows.into_iter().map(DocRow::into_domain).collect::<Result<_, _>>()?;
    items.sort_by(|left, right| {
        right.updated_at.cmp(&left.updated_at).then_with(|| right.id.cmp(&left.id))
    });

    Ok(items)
}

/// 管理端按 id 读取文档
pub async fn get_doc_by_id(pool: &SqlitePool, id: i64) -> Result<Option<Doc>, AppError> {
    let row = sqlx::query_as::<_, DocRow>(
        "SELECT id, slug, title, summary, body, tags_json, section, section_order, sort_order, published_at, updated_at \
         FROM docs WHERE id = ?",
    )
    .bind(id)
    .fetch_optional(pool)
    .await?;

    row.map(DocRow::into_domain).transpose()
}

/// 创建文档
pub async fn create_doc(pool: &SqlitePool, doc: &Doc) -> Result<Doc, AppError> {
    let mut conn = pool.acquire().await?;
    let id = insert_doc(&mut conn, doc, doc.updated_at).await?;

    Ok(Doc {
        id,
        ..doc.clone()
    })
}

async fn insert_doc(
    conn: &mut SqliteConnection,
    doc: &Doc,
    created_at: OffsetDateTime,
) -> Result<i64, AppError> {
    let result = sqlx::query(
        "INSERT INTO docs \
         (slug, title, summary, body, tags_json, section, section_order, sort_order, published_at, created_at, updated_at) \
         VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
    )
    .bind(&doc.slug)
    .bind(&doc.title)
    .bind(&doc.summary)
    .bind(&doc.body)
    .bind(encode_tags(&doc.tags)?)
    .bind(&doc.section)
    .bind(doc.section_order)
    .bind(doc.order)
    .bind(encode_optional_datetime(doc.published_at)?)
    .bind(encode_datetime(created_at)?)
    .bind(encode_datetime(doc.updated_at)?)
    .execute(conn)
    .await
    .map_err(map_write_error)?;

    Ok(result.last_insert_rowid())
}

/// 更新文档；不存在时返回 None
pub async fn update_doc(pool: &SqlitePool, id: i64, doc: &Doc) -> Result<Option<Doc>, AppError> {
    let result = sqlx::query(
        "UPDATE docs SET \
         slug = ?, title = ?, summary = ?, body = ?, tags_json = ?, section = ?, section_order = ?, \
         sort_order = ?, published_at = ?, updated_at = ? WHERE id = ?",
    )
    .bind(&doc.slug)
    .bind(&doc.title)
    .bind(&doc.summary)
    .bind(&doc.body)
    .bind(encode_tags(&doc.tags)?)
    .bind(&doc.section)
    .bind(doc.section_order)
    .bind(doc.order)
    .bind(encode_optional_datetime(doc.published_at)?)
    .bind(encode_datetime(doc.updated_at)?)
    .bind(id)
    .execute(pool)
    .await
    .map_err(map_write_error)?;

    if result.rows_affected() == 0 {
        return Ok(None);
    }

    Ok(Some(Doc {
        id,
        ..doc.clone()
    }))
}

/// 删除文档
pub async fn delete_doc(pool: &SqlitePool, id: i64) -> Result<bool, AppError> {
    let result = sqlx::query("DELETE FROM docs WHERE id = ?").bind(id).execute(pool).await?;

    Ok(result.rows_affected() > 0)
}

/// 管理端作品集列表
pub async fn admin_list_portfolio(pool: &SqlitePool) -> Result<Vec<PortfolioItem>, AppError> {
    let rows = sqlx::query_as::<_, PortfolioRow>(
        "SELECT id, slug, title, summary, body, tags_json, period, links_json, published_at, updated_at, featured, sort_order \
         FROM portfolio_items",
    )
    .fetch_all(pool)
    .await?;

    let mut items: Vec<PortfolioItem> =
        rows.into_iter().map(PortfolioRow::into_domain).collect::<Result<_, _>>()?;
    items.sort_by(|left, right| {
        right.updated_at.cmp(&left.updated_at).then_with(|| right.id.cmp(&left.id))
    });

    Ok(items)
}

/// 管理端按 id 读取作品
pub async fn get_portfolio_by_id(
    pool: &SqlitePool,
    id: i64,
) -> Result<Option<PortfolioItem>, AppError> {
    let row = sqlx::query_as::<_, PortfolioRow>(
        "SELECT id, slug, title, summary, body, tags_json, period, links_json, published_at, updated_at, featured, sort_order \
         FROM portfolio_items WHERE id = ?",
    )
    .bind(id)
    .fetch_optional(pool)
    .await?;

    row.map(PortfolioRow::into_domain).transpose()
}

/// 创建作品
pub async fn create_portfolio_item(
    pool: &SqlitePool,
    item: &PortfolioItem,
) -> Result<PortfolioItem, AppError> {
    let mut conn = pool.acquire().await?;
    let id = insert_portfolio_item(&mut conn, item, item.updated_at).await?;

    Ok(PortfolioItem {
        id,
        ..item.clone()
    })
}

async fn insert_portfolio_item(
    conn: &mut SqliteConnection,
    item: &PortfolioItem,
    created_at: OffsetDateTime,
) -> Result<i64, AppError> {
    let result = sqlx::query(
        "INSERT INTO portfolio_items \
         (slug, title, summary, body, tags_json, period, links_json, published_at, created_at, updated_at, featured, sort_order) \
         VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
    )
    .bind(&item.slug)
    .bind(&item.title)
    .bind(&item.summary)
    .bind(&item.body)
    .bind(encode_tags(&item.tags)?)
    .bind(&item.period)
    .bind(encode_links(&item.links)?)
    .bind(encode_optional_datetime(item.published_at)?)
    .bind(encode_datetime(created_at)?)
    .bind(encode_datetime(item.updated_at)?)
    .bind(i64::from(item.featured))
    .bind(item.order)
    .execute(conn)
    .await
    .map_err(map_write_error)?;

    Ok(result.last_insert_rowid())
}

/// 更新作品；不存在时返回 None
pub async fn update_portfolio_item(
    pool: &SqlitePool,
    id: i64,
    item: &PortfolioItem,
) -> Result<Option<PortfolioItem>, AppError> {
    let result = sqlx::query(
        "UPDATE portfolio_items SET \
         slug = ?, title = ?, summary = ?, body = ?, tags_json = ?, period = ?, links_json = ?, \
         published_at = ?, updated_at = ?, featured = ?, sort_order = ? WHERE id = ?",
    )
    .bind(&item.slug)
    .bind(&item.title)
    .bind(&item.summary)
    .bind(&item.body)
    .bind(encode_tags(&item.tags)?)
    .bind(&item.period)
    .bind(encode_links(&item.links)?)
    .bind(encode_optional_datetime(item.published_at)?)
    .bind(encode_datetime(item.updated_at)?)
    .bind(i64::from(item.featured))
    .bind(item.order)
    .bind(id)
    .execute(pool)
    .await
    .map_err(map_write_error)?;

    if result.rows_affected() == 0 {
        return Ok(None);
    }

    Ok(Some(PortfolioItem {
        id,
        ..item.clone()
    }))
}

/// 删除作品
pub async fn delete_portfolio_item(pool: &SqlitePool, id: i64) -> Result<bool, AppError> {
    let result =
        sqlx::query("DELETE FROM portfolio_items WHERE id = ?").bind(id).execute(pool).await?;

    Ok(result.rows_affected() > 0)
}

/// 管理端开源项目列表
pub async fn admin_list_projects(pool: &SqlitePool) -> Result<Vec<OpenSourceProject>, AppError> {
    let rows = sqlx::query_as::<_, ProjectRow>(
        "SELECT id, slug, name, summary, body, tags_json, repo_url, homepage_url, language, license, archived, featured, sort_order, published_at, updated_at \
         FROM open_source_projects",
    )
    .fetch_all(pool)
    .await?;

    let mut items: Vec<OpenSourceProject> =
        rows.into_iter().map(ProjectRow::into_domain).collect::<Result<_, _>>()?;
    items.sort_by(|left, right| {
        right.updated_at.cmp(&left.updated_at).then_with(|| right.id.cmp(&left.id))
    });

    Ok(items)
}

/// 管理端按 id 读取开源项目
pub async fn get_project_by_id(
    pool: &SqlitePool,
    id: i64,
) -> Result<Option<OpenSourceProject>, AppError> {
    let row = sqlx::query_as::<_, ProjectRow>(
        "SELECT id, slug, name, summary, body, tags_json, repo_url, homepage_url, language, license, archived, featured, sort_order, published_at, updated_at \
         FROM open_source_projects WHERE id = ?",
    )
    .bind(id)
    .fetch_optional(pool)
    .await?;

    row.map(ProjectRow::into_domain).transpose()
}

/// 创建开源项目
pub async fn create_project(
    pool: &SqlitePool,
    project: &OpenSourceProject,
) -> Result<OpenSourceProject, AppError> {
    let mut conn = pool.acquire().await?;
    let id = insert_project(&mut conn, project, project.updated_at).await?;

    Ok(OpenSourceProject {
        id,
        ..project.clone()
    })
}

async fn insert_project(
    conn: &mut SqliteConnection,
    project: &OpenSourceProject,
    created_at: OffsetDateTime,
) -> Result<i64, AppError> {
    let result = sqlx::query(
        "INSERT INTO open_source_projects \
         (slug, name, summary, body, tags_json, repo_url, homepage_url, language, license, archived, featured, sort_order, published_at, created_at, updated_at) \
         VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
    )
    .bind(&project.slug)
    .bind(&project.name)
    .bind(&project.summary)
    .bind(&project.body)
    .bind(encode_tags(&project.tags)?)
    .bind(&project.repo_url)
    .bind(&project.homepage_url)
    .bind(&project.language)
    .bind(&project.license)
    .bind(i64::from(project.archived))
    .bind(i64::from(project.featured))
    .bind(project.order)
    .bind(encode_optional_datetime(project.published_at)?)
    .bind(encode_datetime(created_at)?)
    .bind(encode_datetime(project.updated_at)?)
    .execute(conn)
    .await
    .map_err(map_write_error)?;

    Ok(result.last_insert_rowid())
}

/// 更新开源项目；不存在时返回 None
pub async fn update_project(
    pool: &SqlitePool,
    id: i64,
    project: &OpenSourceProject,
) -> Result<Option<OpenSourceProject>, AppError> {
    let result = sqlx::query(
        "UPDATE open_source_projects SET \
         slug = ?, name = ?, summary = ?, body = ?, tags_json = ?, repo_url = ?, homepage_url = ?, \
         language = ?, license = ?, archived = ?, featured = ?, sort_order = ?, published_at = ?, \
         updated_at = ? WHERE id = ?",
    )
    .bind(&project.slug)
    .bind(&project.name)
    .bind(&project.summary)
    .bind(&project.body)
    .bind(encode_tags(&project.tags)?)
    .bind(&project.repo_url)
    .bind(&project.homepage_url)
    .bind(&project.language)
    .bind(&project.license)
    .bind(i64::from(project.archived))
    .bind(i64::from(project.featured))
    .bind(project.order)
    .bind(encode_optional_datetime(project.published_at)?)
    .bind(encode_datetime(project.updated_at)?)
    .bind(id)
    .execute(pool)
    .await
    .map_err(map_write_error)?;

    if result.rows_affected() == 0 {
        return Ok(None);
    }

    Ok(Some(OpenSourceProject {
        id,
        ..project.clone()
    }))
}

/// 删除开源项目
pub async fn delete_project(pool: &SqlitePool, id: i64) -> Result<bool, AppError> {
    let result =
        sqlx::query("DELETE FROM open_source_projects WHERE id = ?").bind(id).execute(pool).await?;

    Ok(result.rows_affected() > 0)
}

fn sort_articles(items: &mut [Article]) {
    items.sort_by(|left, right| {
        right
            .published_at
            .cmp(&left.published_at)
            .then_with(|| right.updated_at.cmp(&left.updated_at))
            .then_with(|| left.slug.cmp(&right.slug))
    });
}

fn sort_docs(items: &mut [Doc]) {
    items.sort_by(|left, right| {
        left.section_order
            .cmp(&right.section_order)
            .then_with(|| left.section.cmp(&right.section))
            .then_with(|| left.order.cmp(&right.order))
            .then_with(|| left.title.cmp(&right.title))
            .then_with(|| left.id.cmp(&right.id))
    });
}

fn sort_portfolio(items: &mut [PortfolioItem]) {
    items.sort_by(|left, right| {
        left.order
            .cmp(&right.order)
            .then_with(|| right.published_at.cmp(&left.published_at))
            .then_with(|| left.slug.cmp(&right.slug))
    });
}

fn sort_projects(items: &mut [OpenSourceProject]) {
    items.sort_by(|left, right| {
        left.order
            .cmp(&right.order)
            .then_with(|| right.published_at.cmp(&left.published_at))
            .then_with(|| left.slug.cmp(&right.slug))
    });
}

fn map_write_error(error: sqlx::Error) -> AppError {
    if error.as_database_error().is_some_and(|db| db.is_unique_violation()) {
        return DomainError::InvalidInput("slug 已存在".to_string()).into();
    }

    AppError::Database(error)
}

fn encode_datetime(value: OffsetDateTime) -> Result<String, AppError> {
    value
        .to_offset(UtcOffset::UTC)
        .format(&Rfc3339)
        .map_err(|error| AppError::Internal(format!("时间格式化失败：{error}")))
}

fn encode_optional_datetime(value: Option<OffsetDateTime>) -> Result<Option<String>, AppError> {
    value.map(encode_datetime).transpose()
}

fn decode_datetime(value: &str) -> Result<OffsetDateTime, AppError> {
    OffsetDateTime::parse(value, &Rfc3339)
        .map_err(|error| AppError::Internal(format!("内容时间字段损坏：{error}")))
}

fn decode_optional_datetime(value: Option<&str>) -> Result<Option<OffsetDateTime>, AppError> {
    value.map(decode_datetime).transpose()
}

fn encode_tags(tags: &[String]) -> Result<String, AppError> {
    serde_json::to_string(tags)
        .map_err(|error| AppError::Internal(format!("标签序列化失败：{error}")))
}

fn decode_tags(raw: &str) -> Result<Vec<String>, AppError> {
    decode_json(raw, "tags_json")
}

fn decode_json<T: DeserializeOwned>(raw: &str, field: &str) -> Result<T, AppError> {
    serde_json::from_str(raw)
        .map_err(|error| AppError::Internal(format!("内容字段 {field} 损坏：{error}")))
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct LinkJson {
    label: String,
    url: String,
}

fn encode_links(links: &[ExternalLink]) -> Result<String, AppError> {
    let links: Vec<LinkJson> = links
        .iter()
        .map(|link| LinkJson {
            label: link.label.clone(),
            url: link.url.clone(),
        })
        .collect();
    serde_json::to_string(&links)
        .map_err(|error| AppError::Internal(format!("链接序列化失败：{error}")))
}

fn decode_links(raw: &str) -> Result<Vec<ExternalLink>, AppError> {
    let links: Vec<LinkJson> = decode_json(raw, "links_json")?;

    Ok(links
        .into_iter()
        .map(|link| ExternalLink {
            label: link.label,
            url: link.url,
        })
        .collect())
}

#[derive(Debug, FromRow)]
struct ArticleRow {
    id: i64,
    slug: String,
    title: String,
    summary: String,
    body: String,
    tags_json: String,
    published_at: Option<String>,
    updated_at: String,
    featured: i64,
    sort_order: i32,
}

impl ArticleRow {
    fn into_domain(self) -> Result<Article, AppError> {
        Ok(Article {
            id: self.id,
            slug: self.slug,
            title: self.title,
            summary: self.summary,
            body: self.body,
            tags: decode_tags(&self.tags_json)?,
            published_at: decode_optional_datetime(self.published_at.as_deref())?,
            updated_at: decode_datetime(&self.updated_at)?,
            featured: self.featured != 0,
            order: self.sort_order,
        })
    }
}

#[derive(Debug, FromRow)]
struct DocRow {
    id: i64,
    slug: String,
    title: String,
    summary: String,
    body: String,
    tags_json: String,
    section: String,
    section_order: i32,
    sort_order: i32,
    published_at: Option<String>,
    updated_at: String,
}

impl DocRow {
    fn into_domain(self) -> Result<Doc, AppError> {
        Ok(Doc {
            id: self.id,
            slug: self.slug,
            title: self.title,
            summary: self.summary,
            body: self.body,
            tags: decode_tags(&self.tags_json)?,
            section: self.section,
            section_order: self.section_order,
            order: self.sort_order,
            published_at: decode_optional_datetime(self.published_at.as_deref())?,
            updated_at: decode_datetime(&self.updated_at)?,
        })
    }
}

#[derive(Debug, FromRow)]
struct PortfolioRow {
    id: i64,
    slug: String,
    title: String,
    summary: String,
    body: String,
    tags_json: String,
    period: Option<String>,
    links_json: String,
    published_at: Option<String>,
    updated_at: String,
    featured: i64,
    sort_order: i32,
}

impl PortfolioRow {
    fn into_domain(self) -> Result<PortfolioItem, AppError> {
        Ok(PortfolioItem {
            id: self.id,
            slug: self.slug,
            title: self.title,
            summary: self.summary,
            body: self.body,
            tags: decode_tags(&self.tags_json)?,
            period: self.period,
            links: decode_links(&self.links_json)?,
            published_at: decode_optional_datetime(self.published_at.as_deref())?,
            updated_at: decode_datetime(&self.updated_at)?,
            featured: self.featured != 0,
            order: self.sort_order,
        })
    }
}

#[derive(Debug, FromRow)]
struct ProjectRow {
    id: i64,
    slug: String,
    name: String,
    summary: String,
    body: String,
    tags_json: String,
    repo_url: String,
    homepage_url: Option<String>,
    language: Option<String>,
    license: Option<String>,
    archived: i64,
    featured: i64,
    sort_order: i32,
    published_at: Option<String>,
    updated_at: String,
}

impl ProjectRow {
    fn into_domain(self) -> Result<OpenSourceProject, AppError> {
        Ok(OpenSourceProject {
            id: self.id,
            slug: self.slug,
            name: self.name,
            summary: self.summary,
            body: self.body,
            tags: decode_tags(&self.tags_json)?,
            repo_url: self.repo_url,
            homepage_url: self.homepage_url,
            language: self.language,
            license: self.license,
            archived: self.archived != 0,
            published_at: decode_optional_datetime(self.published_at.as_deref())?,
            updated_at: decode_datetime(&self.updated_at)?,
            featured: self.featured != 0,
            order: self.sort_order,
        })
    }
}

#[derive(Debug, FromRow)]
struct SiteProfileRow {
    name: String,
    headline: String,
    bio: String,
    links_json: String,
}

impl SiteProfileRow {
    fn into_domain(self) -> Result<SiteProfile, AppError> {
        Ok(SiteProfile {
            name: self.name,
            headline: self.headline,
            bio: self.bio,
            links: decode_links(&self.links_json)?,
        })
    }
}

#[cfg(test)]
mod tests {
    use std::{fs, path::PathBuf};

    use sqlx::sqlite::SqlitePoolOptions;

    use super::*;
    use crate::content::ImportOutcome;

    fn dt(value: &str) -> OffsetDateTime {
        OffsetDateTime::parse(value, &Rfc3339).unwrap()
    }

    async fn test_pool() -> SqlitePool {
        let pool =
            SqlitePoolOptions::new().max_connections(1).connect("sqlite::memory:").await.unwrap();
        sqlx::migrate!("../migrations").run(&pool).await.unwrap();
        pool
    }

    fn article(slug: &str, published_at: Option<&str>) -> Article {
        Article {
            id: 0,
            slug: slug.to_string(),
            title: "标题".to_string(),
            summary: "摘要".to_string(),
            body: "正文".to_string(),
            tags: vec!["Rust".to_string()],
            published_at: published_at.map(dt),
            updated_at: dt("2026-06-01T00:00:00Z"),
            featured: false,
            order: 0,
        }
    }

    fn doc(slug: &str, section: &str, section_order: i32, order: i32) -> Doc {
        Doc {
            id: 0,
            slug: slug.to_string(),
            title: slug.to_string(),
            summary: "摘要".to_string(),
            body: "正文".to_string(),
            tags: Vec::new(),
            section: section.to_string(),
            section_order,
            order,
            published_at: Some(dt("2026-01-01T00:00:00Z")),
            updated_at: dt("2026-06-01T00:00:00Z"),
        }
    }

    #[tokio::test]
    async fn article_crud_enforces_visibility_and_unique_slug() {
        let pool = test_pool().await;
        let now = dt("2026-06-01T00:00:00Z");

        let draft = create_article(&pool, &article("draft", None)).await.unwrap();
        assert!(draft.id > 0);
        let published = create_article(&pool, &article("published", Some("2026-01-01T00:00:00Z")))
            .await
            .unwrap();
        create_article(&pool, &article("future", Some("2999-01-01T00:00:00Z"))).await.unwrap();

        let visible = list_articles(&pool, now).await.unwrap();
        assert_eq!(visible.len(), 1);
        assert_eq!(visible[0].slug, "published");
        assert!(get_article_by_slug(&pool, "draft", now).await.unwrap().is_none());
        assert!(get_article_by_slug(&pool, "future", now).await.unwrap().is_none());

        let all = admin_list_articles(&pool).await.unwrap();
        assert_eq!(all.len(), 3);

        let duplicate = create_article(&pool, &article("published", None)).await.unwrap_err();
        assert!(matches!(duplicate, AppError::Domain(DomainError::InvalidInput(_))));

        let mut to_publish = article("draft", Some("2026-05-01T00:00:00Z"));
        to_publish.title = "已发布".to_string();
        let updated = update_article(&pool, draft.id, &to_publish).await.unwrap().unwrap();
        assert_eq!(updated.title, "已发布");
        assert!(get_article_by_slug(&pool, "draft", now).await.unwrap().is_some());

        assert!(delete_article(&pool, published.id).await.unwrap());
        assert!(get_article_by_slug(&pool, "published", now).await.unwrap().is_none());
        assert!(update_article(&pool, 999_999, &to_publish).await.unwrap().is_none());
    }

    #[tokio::test]
    async fn fractional_second_visibility_is_respected() {
        let pool = test_pool().await;
        create_article(&pool, &article("fractional", Some("2026-06-01T00:00:00.5Z")))
            .await
            .unwrap();

        let before = dt("2026-06-01T00:00:00Z");
        assert!(list_articles(&pool, before).await.unwrap().is_empty());
        assert!(get_article_by_slug(&pool, "fractional", before).await.unwrap().is_none());

        let after = dt("2026-06-01T00:00:01Z");
        assert_eq!(list_articles(&pool, after).await.unwrap().len(), 1);
        assert!(get_article_by_slug(&pool, "fractional", after).await.unwrap().is_some());
    }

    #[tokio::test]
    async fn docs_portfolio_projects_and_profile_round_trip() {
        let pool = test_pool().await;
        let now = dt("2026-06-01T00:00:00Z");

        create_doc(&pool, &doc("second", "指南", 1, 2)).await.unwrap();
        create_doc(&pool, &doc("first", "指南", 1, 1)).await.unwrap();
        let docs = list_docs(&pool, now).await.unwrap();
        assert_eq!(docs[0].slug, "first");
        assert_eq!(docs[1].slug, "second");

        let item = PortfolioItem {
            id: 0,
            slug: "work".to_string(),
            title: "作品".to_string(),
            summary: "摘要".to_string(),
            body: "正文".to_string(),
            tags: vec!["Web".to_string()],
            period: Some("2026".to_string()),
            links: vec![ExternalLink {
                label: "站点".to_string(),
                url: "https://example.com".to_string(),
            }],
            published_at: Some(dt("2026-01-01T00:00:00Z")),
            updated_at: dt("2026-06-01T00:00:00Z"),
            featured: true,
            order: 1,
        };
        let saved_item = create_portfolio_item(&pool, &item).await.unwrap();
        let loaded = get_portfolio_by_slug(&pool, "work", now).await.unwrap().unwrap();
        assert_eq!(loaded.links, item.links);
        assert_eq!(list_featured_portfolio(&pool, now).await.unwrap().len(), 1);

        let project = OpenSourceProject {
            id: 0,
            slug: "tool".to_string(),
            name: "工具".to_string(),
            summary: "摘要".to_string(),
            body: "正文".to_string(),
            tags: Vec::new(),
            repo_url: "https://example.com/repo".to_string(),
            homepage_url: None,
            language: Some("Rust".to_string()),
            license: Some("MIT".to_string()),
            archived: false,
            published_at: Some(dt("2026-01-01T00:00:00Z")),
            updated_at: dt("2026-06-01T00:00:00Z"),
            featured: true,
            order: 0,
        };
        let saved_project = create_project(&pool, &project).await.unwrap();
        assert_eq!(get_project_by_id(&pool, saved_project.id).await.unwrap().unwrap().name, "工具");
        assert_eq!(list_featured_projects(&pool, now).await.unwrap().len(), 1);
        assert!(delete_portfolio_item(&pool, saved_item.id).await.unwrap());
        assert!(delete_project(&pool, saved_project.id).await.unwrap());

        let profile = SiteProfile {
            name: "TrifingZW".to_string(),
            headline: "定位".to_string(),
            bio: "简介".to_string(),
            links: vec![ExternalLink {
                label: "GitHub".to_string(),
                url: "https://github.com/TrifingZW".to_string(),
            }],
        };
        save_site_profile(&pool, &profile, now).await.unwrap();
        assert_eq!(get_site_profile(&pool).await.unwrap(), profile);
    }

    #[tokio::test]
    async fn imports_legacy_content_only_once() {
        struct Fixture(PathBuf);
        impl Drop for Fixture {
            fn drop(&mut self) {
                let _ = fs::remove_dir_all(&self.0);
            }
        }

        let root = std::env::temp_dir().join(format!("trifingzw-import-{}", uuid::Uuid::new_v4()));
        fs::create_dir_all(root.join("articles")).unwrap();
        fs::create_dir_all(root.join("docs")).unwrap();
        fs::create_dir_all(root.join("portfolio")).unwrap();
        fs::create_dir_all(root.join("open-source")).unwrap();
        fs::write(
            root.join("site.toml"),
            "name = \"TrifingZW\"\nheadline = \"定位\"\nbio = \"简介\"\n",
        )
        .unwrap();
        fs::write(
            root.join("articles/welcome.md"),
            "---\ntitle = \"欢迎\"\nsummary = \"摘要\"\npublished_at = \"2026-01-01T00:00:00Z\"\nupdated_at = \"2026-01-01T00:00:00Z\"\n---\n\n正文\n",
        )
        .unwrap();
        let fixture = Fixture(root);
        let pool = test_pool().await;

        let first = crate::content::import_legacy_content(&pool, &fixture.0).await.unwrap();
        assert_eq!(
            first,
            ImportOutcome::Imported {
                articles: 1,
                docs: 0,
                portfolio: 0,
                projects: 0,
            }
        );
        let second = crate::content::import_legacy_content(&pool, &fixture.0).await.unwrap();
        assert_eq!(second, ImportOutcome::Skipped);

        let now = dt("2026-06-01T00:00:00Z");
        assert_eq!(list_articles(&pool, now).await.unwrap().len(), 1);
        assert_eq!(get_site_profile(&pool).await.unwrap().name, "TrifingZW");
    }
}
