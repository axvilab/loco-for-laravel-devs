# loco-for-laravel-devs

A complete blog built with [Loco](https://loco.rs) (Rust), step by step. This is the companion code for the book **Loco for Laravel Developers** by Vitaly Ax.

Every step of the book is a git tag. Each one builds, passes `cargo test`, and is clean under `cargo clippy -- -D warnings`.

| Tag | What the blog gains |
|---|---|
| [`step-01-new`](../../tree/step-01-new) | `loco new`: the generated app, routes, `/_ping` |
| [`step-02-posts-model`](../../tree/step-02-posts-model) | Posts model, migration, entity, slug and validation |
| [`step-03-public-pages`](../../tree/step-03-public-pages) | Public pages: Tera layout and partials, Markdown, pagination |
| [`step-04-tags`](../../tree/step-04-tags) | Tags: many-to-many join table, eager loading |
| [`step-05-auth-authors`](../../tree/step-05-auth-authors) | Authors: database sessions with remember me, login page, posts belong to users |
| [`step-06-admin`](../../tree/step-06-admin) | HTMX admin: CRUD, 422 validation, flash messages |
| [`step-07-uploads`](../../tree/step-07-uploads) | Image uploads: multipart, `ctx.storage` configured in YAML |
| [`step-08-background-work`](../../tree/step-08-background-work) | Background worker with retries and unique jobs, email notifications |
| [`step-09-scheduler-tasks`](../../tree/step-09-scheduler-tasks) | Scheduler and tasks, persistent queue with retention |
| [`step-10-rss-sitemap`](../../tree/step-10-rss-sitemap) | `/feed.xml`, `/sitemap.xml`, `/robots.txt` |
| [`step-11-caching`](../../tree/step-11-caching) | Page cache in the database and ETags, measured under load |
| [`step-12-tests`](../../tree/step-12-tests) | Request and model tests, snapshots |
| [`step-13-deploy`](../../tree/step-13-deploy) | Production config on Postgres (queue reaper, retention), Dockerfile, docker-compose |

## Run it

Development (SQLite, no setup):

```sh
cd blog
cargo loco start --server-and-worker   # http://localhost:5150
```

Production-like stack (Postgres, migrations, web, worker, scheduler, Mailpit):

```sh
cd blog
cp .env.example .env    # set JWT_SECRET and SESSION_SECRET to: openssl rand -base64 48
docker compose up --build
```

Catch up to any chapter with `git checkout step-06-admin` (any tag from the table).

## Checks

`./scripts/check.sh` runs clippy and the tests in Docker (no Rust on the host), then starts the production stack and checks that it answers. Pass tags to check them too: `./scripts/check.sh main step-06-admin`.

Versions: Loco 1.3.1, SeaORM 2.0, Tera 2, Axum 0.8, Rust 1.97. This is the code for version 1.1 of the book, which was moved to Loco 1.3.

### Book 1.0 (Loco 1.2)

Version 1.0 of the book was written on Loco 1.2.0. Its code is kept under the tags `v1.0-step-01-new` … `v1.0-step-13-deploy`. If you're reading 1.0, either use those tags or grab the free 1.1 update from your Leanpub library.

## License

MIT, see [LICENSE](LICENSE).

## Українською

Повний блог на Loco, зібраний крок за кроком. Це код до книги **«Loco для Laravel-розробника»** (Vitaly Ax). Кожен розділ книги відповідає тегу з таблиці вище: `git checkout step-04-tags` повертає проєкт рівно у стан кінця розділу. Кожен тег збирається і проходить тести. Перевірка в Docker: `./scripts/check.sh`.

Це код для версії 1.1 книги (Loco 1.3). Код версії 1.0 (Loco 1.2) лишився під тегами `v1.0-step-01-new` … `v1.0-step-13-deploy`.
