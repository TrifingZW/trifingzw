-- 文章
CREATE TABLE IF NOT EXISTS articles (
    id           INTEGER PRIMARY KEY AUTOINCREMENT NOT NULL,
    slug         TEXT NOT NULL UNIQUE,
    title        TEXT NOT NULL,
    summary      TEXT NOT NULL,
    body         TEXT NOT NULL,
    tags_json    TEXT NOT NULL DEFAULT '[]',
    published_at TEXT,
    created_at   TEXT NOT NULL,
    updated_at   TEXT NOT NULL,
    featured     INTEGER NOT NULL DEFAULT 0,
    sort_order   INTEGER NOT NULL DEFAULT 0
);

CREATE INDEX IF NOT EXISTS idx_articles_published ON articles(published_at);

-- 文档
CREATE TABLE IF NOT EXISTS docs (
    id            INTEGER PRIMARY KEY AUTOINCREMENT NOT NULL,
    slug          TEXT NOT NULL UNIQUE,
    title         TEXT NOT NULL,
    summary       TEXT NOT NULL,
    body          TEXT NOT NULL,
    tags_json     TEXT NOT NULL DEFAULT '[]',
    section       TEXT NOT NULL,
    section_order INTEGER NOT NULL DEFAULT 0,
    sort_order    INTEGER NOT NULL DEFAULT 0,
    published_at  TEXT,
    created_at    TEXT NOT NULL,
    updated_at    TEXT NOT NULL
);

CREATE INDEX IF NOT EXISTS idx_docs_published ON docs(published_at);
CREATE INDEX IF NOT EXISTS idx_docs_section ON docs(section_order, section, sort_order);

-- 作品集
CREATE TABLE IF NOT EXISTS portfolio_items (
    id           INTEGER PRIMARY KEY AUTOINCREMENT NOT NULL,
    slug         TEXT NOT NULL UNIQUE,
    title        TEXT NOT NULL,
    summary      TEXT NOT NULL,
    body         TEXT NOT NULL,
    tags_json    TEXT NOT NULL DEFAULT '[]',
    period       TEXT,
    links_json   TEXT NOT NULL DEFAULT '[]',
    published_at TEXT,
    created_at   TEXT NOT NULL,
    updated_at   TEXT NOT NULL,
    featured     INTEGER NOT NULL DEFAULT 0,
    sort_order   INTEGER NOT NULL DEFAULT 0
);

CREATE INDEX IF NOT EXISTS idx_portfolio_published ON portfolio_items(published_at);

-- 开源项目
CREATE TABLE IF NOT EXISTS open_source_projects (
    id           INTEGER PRIMARY KEY AUTOINCREMENT NOT NULL,
    slug         TEXT NOT NULL UNIQUE,
    name         TEXT NOT NULL,
    summary      TEXT NOT NULL,
    body         TEXT NOT NULL,
    tags_json    TEXT NOT NULL DEFAULT '[]',
    repo_url     TEXT NOT NULL,
    homepage_url TEXT,
    language     TEXT,
    license      TEXT,
    archived     INTEGER NOT NULL DEFAULT 0,
    featured     INTEGER NOT NULL DEFAULT 0,
    sort_order   INTEGER NOT NULL DEFAULT 0,
    published_at TEXT,
    created_at   TEXT NOT NULL,
    updated_at   TEXT NOT NULL
);

CREATE INDEX IF NOT EXISTS idx_open_source_published ON open_source_projects(published_at);

-- 站点资料（单行）
CREATE TABLE IF NOT EXISTS site_profile (
    id         INTEGER PRIMARY KEY CHECK (id = 1),
    name       TEXT NOT NULL,
    headline   TEXT NOT NULL,
    bio        TEXT NOT NULL,
    links_json TEXT NOT NULL DEFAULT '[]',
    updated_at TEXT NOT NULL
);
