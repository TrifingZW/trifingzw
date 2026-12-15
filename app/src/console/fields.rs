use leptos::prelude::*;

/// 单行文本字段
#[component]
pub fn TextField(
    /// 字段标签
    #[prop(into)]
    label: String,
    /// 字段值信号
    value: RwSignal<String>,
    /// 辅助说明
    #[prop(optional, into)]
    hint: Option<String>,
    /// 输入类型
    #[prop(optional, into)]
    input_type: Option<String>,
    /// 是否必填
    #[prop(default = false)]
    required: bool,
) -> impl IntoView {
    let input_type = input_type.unwrap_or_else(|| "text".to_string());

    view! {
        <label class="field">
            <span class="field-label">
                {label}
                {if required { " *" } else { "" }}
            </span>
            <input
                class="field-input"
                type=input_type
                value=move || value.get()
                prop:value=move || value.get()
                on:input=move |ev| value.set(event_target_value(&ev))
                required=required
            />
            {hint.map(|hint| view! { <span class="field-hint">{hint}</span> })}
        </label>
    }
}

/// 多行文本字段
#[component]
pub fn TextAreaField(
    /// 字段标签
    #[prop(into)]
    label: String,
    /// 字段值信号
    value: RwSignal<String>,
    /// 辅助说明
    #[prop(optional, into)]
    hint: Option<String>,
    /// 显示行数
    #[prop(default = 16)]
    rows: usize,
) -> impl IntoView {
    view! {
        <label class="field">
            <span class="field-label">{label}</span>
            <textarea
                class="field-input field-textarea"
                rows=rows.to_string()
                prop:value=move || value.get()
                on:input=move |ev| value.set(event_target_value(&ev))
            >
                {move || value.get()}
            </textarea>
            {hint.map(|hint| view! { <span class="field-hint">{hint}</span> })}
        </label>
    }
}

/// 复选框字段
#[component]
pub fn CheckboxField(
    /// 字段标签
    #[prop(into)]
    label: String,
    /// 字段值信号
    value: RwSignal<bool>,
) -> impl IntoView {
    view! {
        <label class="field-checkbox">
            <input
                type="checkbox"
                checked=move || value.get()
                prop:checked=move || value.get()
                on:change=move |ev| value.set(event_target_checked(&ev))
            />
            <span>{label}</span>
        </label>
    }
}
