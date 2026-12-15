use pulldown_cmark::{Options, Parser, html};

/// 将 Markdown 渲染为安全的 HTML
pub fn render_markdown(source: &str) -> String {
    let mut options = Options::empty();
    options.insert(Options::ENABLE_TABLES);
    options.insert(Options::ENABLE_STRIKETHROUGH);
    options.insert(Options::ENABLE_TASKLISTS);
    options.insert(Options::ENABLE_FOOTNOTES);

    let parser = Parser::new_ext(source, options);
    let mut html_output = String::new();
    html::push_html(&mut html_output, parser);

    ammonia::clean(&html_output)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn renders_markdown_structure() {
        let html = render_markdown("# 标题\n\n- 项目\n\n| A | B |\n| - | - |\n| 1 | 2 |");

        assert!(html.contains("<h1>标题</h1>"));
        assert!(html.contains("<li>项目</li>"));
        assert!(html.contains("<table>"));
    }

    #[test]
    fn removes_unsafe_html() {
        let html = render_markdown("<script>alert(1)</script>\n\n[链接](javascript:alert(1))");

        assert!(!html.contains("<script"));
        assert!(!html.contains("javascript:"));
    }
}
