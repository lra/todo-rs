use topcoat::{
    Result,
    context::Cx,
    router::{
        error::{SeeOther, not_found, see_other},
        href, module_param, route,
    },
};

use crate::features::todo::Todo;

module_param!(pub id: u64 else bad_request);

#[route(POST "./toggle")]
pub async fn toggle(cx: &Cx) -> Result<SeeOther> {
    if !Todo::toggle(cx, *id(cx)?).await? {
        return Err(not_found().into());
    }
    Ok(see_other(href!(crate::app::home).resolve(cx)))
}

#[route(POST "./delete")]
pub async fn delete(cx: &Cx) -> Result<SeeOther> {
    Todo::remove(cx, *id(cx)?).await?;
    Ok(see_other(href!(crate::app::home).resolve(cx)))
}
