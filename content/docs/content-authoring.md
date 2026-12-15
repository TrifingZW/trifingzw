---
title = "内容编写规范"
summary = "内容文件的位置、字段与发布规则。"
section = "指南"
section_order = 1
order = 2
published_at = "2026-12-05T10:00:00Z"
updated_at = "2026-12-15T10:00:00Z"
tags = ["文档", "Markdown"]
---

所有公开内容以 Markdown 文件保存在 `content/` 目录下。页面标题由 frontmatter 的 `title` 或 `name` 生成，正文建议从二级标题开始。

## 发布规则

`published_at` 为空或晚于当前时间时，内容不会出现在公开页面中。`updated_at` 为必填字段，时间格式统一使用 RFC3339。

## 安全

Markdown 在服务端转换为 HTML，并在输出前进行清理，原始脚本与不安全链接会被移除。
