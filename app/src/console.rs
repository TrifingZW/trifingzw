mod articles;
mod dashboard;
mod docs;
mod fields;
mod layout;
mod list;
mod open_source;
mod portfolio;
mod site;

use leptos::prelude::ServerFnError;

/// 去除 ServerFunction 错误前缀
pub(super) fn error_text(error: ServerFnError) -> String {
    let text = error.to_string();
    text.strip_prefix("error running server function: ").unwrap_or(&text).to_string()
}

pub use articles::ConsoleArticleEditorPage;
pub use dashboard::ConsoleDashboardPage;
pub use docs::ConsoleDocEditorPage;
pub use layout::{ConsoleLayout, ConsoleLoginPage};
pub use list::{
    ConsoleArticleListPage, ConsoleDocListPage, ConsoleOpenSourceListPage, ConsolePortfolioListPage,
};
pub use open_source::ConsoleOpenSourceEditorPage;
pub use portfolio::ConsolePortfolioEditorPage;
pub use site::ConsoleSitePage;
