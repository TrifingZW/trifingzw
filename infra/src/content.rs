//! 公开内容：Markdown 渲染、数据库仓储与旧文件导入。

mod import;
mod markdown;
mod repository;

pub use import::{ImportOutcome, import_legacy_content};
pub use markdown::render_markdown;
pub use repository::{
    admin_list_articles, admin_list_docs, admin_list_portfolio, admin_list_projects,
    create_article, create_doc, create_portfolio_item, create_project, delete_article, delete_doc,
    delete_portfolio_item, delete_project, get_article_by_id, get_article_by_slug, get_doc_by_id,
    get_doc_by_slug, get_optional_site_profile, get_portfolio_by_id, get_portfolio_by_slug,
    get_project_by_id, get_project_by_slug, get_site_profile, list_articles, list_docs,
    list_featured_portfolio, list_featured_projects, list_portfolio, list_projects,
    save_site_profile, update_article, update_doc, update_portfolio_item, update_project,
};
