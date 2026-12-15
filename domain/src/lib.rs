//! 领域层：纯业务模型与错误，不依赖任何基础设施。

pub mod article;
pub mod content;
pub mod doc;
pub mod error;
pub mod link;
pub mod portfolio;
pub mod project;
pub mod site;
pub mod user;

pub use article::Article;
pub use content::{format_date, is_visible, validate_required, validate_slug};
pub use doc::Doc;
pub use error::DomainError;
pub use link::ExternalLink;
pub use portfolio::PortfolioItem;
pub use project::OpenSourceProject;
pub use site::SiteProfile;
pub use user::User;
