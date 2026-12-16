# Markdown 编辑器

控制台正文使用的 CodeMirror 6 Markdown 工作台。

## 构建

```sh
npm install
npm run build
```

构建产物写入 `public/editor/`，由服务端作为静态资源提供；公开站点不会加载这些资源，仅在打开控制台内容编辑页时按需加载。
