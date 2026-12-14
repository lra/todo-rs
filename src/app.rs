mod todos;

use topcoat::{
    Result,
    asset::{AssetBundle, RouterBuilderAssetExt, asset},
    context::Cx,
    router::{RouterBuilder, Slot, href, layout, module_router, page},
    view::{View, class, component, view},
};

use crate::features::todo::{MAX_TITLE_LEN, Todo};

/// Builds the application's router.
pub fn router() -> RouterBuilder {
    // The pages and layouts of this module and its submodules, with paths derived
    // from the module tree.
    module_router!().assets(AssetBundle::load().unwrap())
}

#[layout]
async fn root(cx: &Cx, slot: Slot<'_>) -> Result<impl View> {
    Ok(view! {
        <!DOCTYPE html>
        <html lang="en">
            <head>
                <meta charset="utf-8">
                <meta name="viewport" content="width=device-width, initial-scale=1">
                <title>"Todos"</title>
                <link rel="stylesheet" href=(asset!("styles.css"))>
                topcoat::dev::script()
            </head>
            <body>(slot)</body>
        </html>
    })
}

/// The todo list, with a form to add a todo.
#[page]
async fn home(cx: &Cx) -> Result<impl View> {
    let todos = Todo::list(cx).await?;
    let remaining = todos.iter().filter(|todo| !todo.done).count();
    // The progress bar only shows when there are todos; `max(1)` keeps the empty
    // list from dividing by zero.
    let done_percent = (todos.len() - remaining) * 100 / todos.len().max(1);

    Ok(view! {
        <main>
            <h1>"Todos"</h1>
            <form class="new-todo" method="post" action=(href!(todos::create))>
                <input
                    type="text"
                    name="title"
                    aria-label="New todo"
                    placeholder="What needs doing?"
                    maxlength=(MAX_TITLE_LEN)
                    required=""
                    autofocus=""
                >
                <button type="submit">"Add"</button>
            </form>
            if todos.is_empty() {
                <p class="empty">"Nothing to do."</p>
            } else {
                <ul class="todos">
                    #[key(todo.id)]
                    for todo in &todos {
                        todo_item(todo: todo)
                    }
                </ul>
                <div class="summary">
                    // The text below says the same thing, so screen readers skip the bar.
                    <div class="progress" aria-hidden="true">
                        <div class="progress-fill" style=(format!("width: {done_percent}%"))></div>
                    </div>
                    <p class="remaining">
                        if remaining == 0 {
                            "All done!"
                        } else {
                            (remaining)
                            if remaining == 1 {
                                " item left"
                            } else {
                                " items left"
                            }
                        }
                    </p>
                </div>
            }
        </main>
    })
}

/// One row of the list: a button that marks the todo as done or not done, its
/// title, and a button that deletes it.
///
/// The row's view transition name is unique to the todo, so after each change the
/// browser can match the row on the old page with the same row on the new page and
/// animate it into place. See `styles.css`.
#[component]
async fn todo_item(cx: &Cx, todo: &Todo) -> Result<impl View> {
    Ok(view! {
        <li
            class=(class!("todo", "done" if todo.done))
            style=(format!("view-transition-name: todo-{}", todo.id))
        >
            <form method="post" action=(href!(todos::id::toggle, todos::id: todo.id))>
                <button
                    type="submit"
                    class="toggle"
                    aria-label="Done"
                    aria-pressed=(if todo.done { "true" } else { "false" })
                ></button>
            </form>
            <span class="title">(&todo.title)</span>
            <form method="post" action=(href!(todos::id::delete, todos::id: todo.id))>
                <button type="submit" class="delete" aria-label="Delete" title="Delete">
                    "×"
                </button>
            </form>
        </li>
    })
}
