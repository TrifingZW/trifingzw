use leptos::prelude::*;

/// 外部链接，带方向箭头并在新窗口打开
#[component]
pub fn ExternalLink(
    /// 目标地址
    #[prop(into)]
    href: String,
    /// 链接内容
    children: Children,
) -> impl IntoView {
    view! {
        <a class="external-link" href=href target="_blank" rel="noopener noreferrer">
            {children()}
            <span class="external-arrow" aria-hidden="true">"↗"</span>
        </a>
    }
}
