use {
    crate::views::recipe_form::{RecipeForm, RecipeFormMode},
    api::{APP_NAME, RecipeBuilder, get_recipe, page_title},
    db::Slug,
    dioxus::prelude::*,
};

#[component]
pub fn RecipeEdit(recipe_key: Slug) -> Element {
    let recipe = {
        let recipe_key = recipe_key.clone();
        use_server_future(move || get_recipe(recipe_key.clone()))?
    };
    let body = match recipe.cloned() {
        Some(Ok(detail)) => rsx! {
            RecipeForm {
                initial: RecipeBuilder::from(detail),
                mode: RecipeFormMode::Edit {
                    recipe_key: recipe_key.clone(),
                },
            }
        },
        Some(Err(e)) => rsx! {
            p { class: "error", "Error loading recipe: {e}" }
        },
        None => rsx! {
            p { "Loading..." }
        },
    };

    rsx! {
        document::Title { "{page_title(APP_NAME)}" }
        {body}
    }
}
