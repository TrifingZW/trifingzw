//! 内容通用规则：slug、可见性与日期格式化。

use time::OffsetDateTime;

use crate::DomainError;

/// 校验 slug 仅包含小写字母、数字与单个连字符
pub fn validate_slug(slug: &str) -> Result<(), DomainError> {
    let valid_chars =
        slug.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-');
    let valid_shape =
        !slug.is_empty() && !slug.starts_with('-') && !slug.ends_with('-') && !slug.contains("--");

    if !valid_chars || !valid_shape {
        return Err(DomainError::InvalidInput(format!(
            "slug 只能包含小写字母、数字和连字符：{slug}"
        )));
    }

    Ok(())
}

/// 校验必填文本字段非空
pub fn validate_required(field: &str, value: &str) -> Result<(), DomainError> {
    if value.trim().is_empty() {
        return Err(DomainError::InvalidInput(format!("{field} 不能为空")));
    }

    Ok(())
}

/// 判断发布时间在当前时刻是否已经可见
pub fn is_visible(published_at: Option<OffsetDateTime>, now: OffsetDateTime) -> bool {
    published_at.is_some_and(|published_at| published_at <= now)
}

/// 将时间格式化为 `YYYY-MM-DD`
pub fn format_date(value: OffsetDateTime) -> String {
    let date = value.date();
    format!("{:04}-{:02}-{:02}", date.year(), u8::from(date.month()), date.day())
}
