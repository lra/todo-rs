# todo-rs

A basic todo web app written in Rust with [Topcoat](https://github.com/tokio-rs/topcoat). Todos are stored in a local SQLite database through the [Toasty](https://github.com/tokio-rs/toasty) ORM.

You can add a todo, mark it as done or not done, and delete it. A progress bar under the list shows how much is done. The page is rendered on the server and every action is a plain HTML form, so the app works without JavaScript.

In browsers that support cross-document view transitions, each change is animated: a new todo slides in, a deleted todo slides out, the other todos move into place, and the progress bar grows or shrinks. The animations come from CSS alone, and they are off for people who ask their system for reduced motion.

## Development

Install the tools pinned in `mise.toml` (Rust, the Topcoat CLI, and flyctl) with [mise](https://mise.jdx.dev):

```sh
mise install
```

Create the database tables by applying the migrations in `toasty/`:

```sh
cargo run -- toasty migration apply
```

The database is stored in `data.db`. Set `DATABASE_URL` to use another file, for example `DATABASE_URL=sqlite:/path/to/todos.db`. After changing a model, generate a new migration and apply it:

```sh
cargo run -- toasty migration generate --name <description>
cargo run -- toasty migration apply
```

Start the development server, which rebuilds the app and reloads the page when you edit its source:

```sh
topcoat dev
```

Then open <http://127.0.0.1:3000>. Set `HOST` and `PORT` to change the address.

To run without the dev server, bundle the assets next to the binary first:

```sh
topcoat asset bundle
cargo run
```

## Deployment

The app runs on [Fly.io](https://fly.io), configured in `fly.toml`. The `Dockerfile` builds the binary and its asset bundle with the tools from `mise.toml`. When the container starts, it applies pending migrations and then starts the server.

The database is a SQLite file on a Fly volume mounted at `/data`, so it survives deploys. A volume belongs to one machine, so the app must run on exactly one machine. The machine stops when idle and starts again on the next request.

Log in once, then deploy:

```sh
fly auth login
fly deploy
```

`fly deploy` creates the `data` volume on the first deploy. To create the app from scratch under another name, change `app` in `fly.toml`, then run `fly apps create <name>` and `fly deploy --ha=false`.

## Routes

| Method | Path | Does |
| --- | --- | --- |
| `GET` | `/` | Shows the list and the form that adds a todo. |
| `POST` | `/todos` | Adds a todo. Blank titles are ignored; titles over 200 characters get a 400. |
| `POST` | `/todos/{id}/toggle` | Marks a todo as done, or as not done. Returns 404 for an unknown todo. |
| `POST` | `/todos/{id}/delete` | Deletes a todo. |

Each `POST` redirects back to `/`, so reloading the page does not submit the form again.

## Project structure

| Path | Contents |
| --- | --- |
| `src/app.rs` | The router, the page layout, and the todo list page. |
| `src/app/todos.rs`, `src/app/todos/` | The routes that add, toggle, and delete todos. |
| `src/features/todo.rs` | The `Todo` model and its database queries. |
| `src/db.rs` | The database connection. |
| `styles.css` | The stylesheet, served through Topcoat's asset bundle. |
| `toasty/` | The database migrations. |
| `mise.toml` | The tool versions, used locally and by the `Dockerfile`. |
| `Dockerfile`, `fly.toml` | The container image and the Fly.io configuration. |

Pages in `app` use features. A feature never imports from `app`.

## Learn more

- [Topcoat: getting started](https://github.com/tokio-rs/topcoat/blob/main/docs/getting_started.md)
- [Topcoat guides](https://github.com/tokio-rs/topcoat/tree/main#learn-topcoat)
