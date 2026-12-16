import { expect, test } from "@playwright/test";

test("主页渲染站点资料与栏目", async ({ page }) => {
  await page.goto("/");

  await expect(page).toHaveTitle("TrifingZW");
  await expect(page.locator("h1.hero-name")).toHaveText("TrifingZW");
  await expect(page.locator(".hero-bio")).not.toBeEmpty();
  await expect(page.locator(".home-section")).toHaveCount(4);
});

test("文章列表与详情可访问", async ({ page }) => {
  await page.goto("/articles");

  await expect(page).toHaveTitle("文章 | TrifingZW");
  await expect(page.locator(".content-row").first()).toBeVisible();

  await page.locator(".content-row").first().click();
  await expect(page.locator("article.detail-page")).toBeVisible();
  await expect(page.locator(".markdown-body")).toBeVisible();
});

test("文档、作品集与开源项目页面可访问", async ({ page }) => {
  await page.goto("/docs");
  await expect(page.locator(".doc-section").first()).toBeVisible();
  await page.locator(".content-row").first().click();
  await expect(page.locator(".docs-nav")).toBeVisible();
  await expect(page.locator(".markdown-body")).toBeVisible();

  await page.goto("/portfolio");
  await expect(page.locator(".content-row").first()).toBeVisible();
  await page.locator(".content-row").first().click();
  await expect(page.locator("article.detail-page")).toBeVisible();

  await page.goto("/open-source");
  await expect(page.locator(".content-row").first()).toBeVisible();
  await page.locator(".content-row").first().click();
  await expect(page.locator("article.detail-page")).toBeVisible();
});

test("不存在的路由与内容返回 404 页面", async ({ page }) => {
  const response = await page.goto("/not-exists");
  expect(response?.status()).toBe(404);
  await expect(page.locator(".not-found-code")).toHaveText("404");

  const article = await page.goto("/articles/not-exists");
  expect(article?.status()).toBe(404);
  await expect(page.locator(".not-found-code")).toHaveText("404");
});

test("控制台未登录时展示登录入口", async ({ page }) => {
  await page.goto("/console");
  await expect(page.locator(".console-login-form")).toBeVisible();
});

test("管理员登录后可访问控制台", async ({ page }) => {
  await page.goto("/console/login");
  await page.getByLabel("用户名").fill("admin");
  await page.getByLabel("密码").fill("admin123");
  await page.getByRole("button", { name: "登录" }).click();

  await expect(page.locator(".console-shell")).toBeVisible();
  await expect(page.locator(".console-stats")).toBeVisible();

  await page.goto("/console/articles");
  await expect(page.locator(".console-table-row").first()).toBeVisible();
});

test("管理员可使用 Markdown 工作台与沉浸模式", async ({ page }) => {
  await page.goto("/console/login");
  await page.getByLabel("用户名").fill("admin");
  await page.getByLabel("密码").fill("admin123");
  await page.getByRole("button", { name: "登录" }).click();

  await page.goto("/console/articles/1");
  await expect(page.locator(".md-workbench .cm-editor")).toBeVisible({ timeout: 15000 });
  await expect(page.locator(".md-preview")).not.toBeEmpty();

  await page.locator(".md-tool").filter({ hasText: /^沉浸$/ }).click();
  await expect(page.locator(".md-workbench")).toHaveClass(/is-immersive/);

  await page.keyboard.press("Escape");
  await expect(page.locator(".md-workbench")).not.toHaveClass(/is-immersive/);
});
