pub mod id;

use serde::Deserialize;
use topcoat::{
    Result,
    context::Cx,
    router::{
        content::Form,
        error::{SeeOther, bad_request, see_other},
        href, route,
    },
};

use crate::features::todo::{MAX_TITLE_LEN, Todo};

/// The fields of the form that adds a todo.
#[derive(Deserialize)]
pub struct NewTodo {
    title: String,
}

#[route(POST)]
pub async fn create(cx: &Cx, Form(new_todo): Form<NewTodo>) -> Result<SeeOther> {
    let title = new_todo.title.trim();
    if title.chars().count() > MAX_TITLE_LEN {
        return Err(bad_request(format!(
            "A todo can be at most {MAX_TITLE_LEN} characters long."
        ))
        .into());
    }
    if !title.is_empty() {
        Todo::add(cx, title).await?;
    }

    // Redirect back to the list so a reload does not submit the form again.
    Ok(see_other(href!(super::home).resolve(cx)))
}
