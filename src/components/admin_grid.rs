use leptos::prelude::*;

use crate::api::admin::entries::UpdateEntry;
use crate::database::entry::DatabaseEntry;

#[component]
fn TextCell(
    value: Option<String>,
    #[prop(into)] on_change: Callback<Option<String>>,
) -> impl IntoView {
    view! {
        <input
            type="text"
            value=value.unwrap_or_default()
            on:change=move |ev| {
                let text = event_target_value(&ev);
                let text = text.trim();
                on_change.run((!text.is_empty()).then(|| text.to_string()));
            }
        />
    }
}

#[component]
pub fn RowEntry(entry: DatabaseEntry) -> impl IntoView {
    let row = RwSignal::new(entry);
    let save = ServerAction::<UpdateEntry>::new();

    // Change one field locally, then send the whole row to the server
    let set = move |change: fn(&mut DatabaseEntry, Option<String>)| {
        move |value: Option<String>| {
            row.update(|r| change(r, value));
            save.dispatch(UpdateEntry { entry: row.get() });
        }
    };

    view! {
        <tr
            class:saving=move || save.pending().get()
            class:error=move || matches!(save.value().get(), Some(Err(_)))
        >
            <td><TextCell value=row.get_untracked().flavor on_change=set(|r, v| r.flavor = v)/></td>
            <td><TextCell value=row.get_untracked().shape  on_change=set(|r, v| r.shape = v)/></td>
            <td><TextCell value=row.get_untracked().logo   on_change=set(|r, v| r.logo = v)/></td>
            <td><TextCell value=row.get_untracked().origin on_change=set(|r, v| r.origin = v)/></td>
            <td><TextCell value=row.get_untracked().design on_change=set(|r, v| r.design = v)/></td>
            <td class="center">
                <input
                    type="checkbox"
                    checked=row.get_untracked().gem.unwrap_or(false)
                    on:change=move |ev| {
                        let checked = event_target_checked(&ev);
                        row.update(|r| r.gem = Some(checked));
                        save.dispatch(UpdateEntry { entry: row.get() });
                    }
                />
            </td>
            <td class="num">
                <input
                    type="number"
                    value=row.get_untracked().year.map(|y| y.to_string()).unwrap_or_default()
                    on:change=move |ev| {
                        let year = event_target_value(&ev).trim().parse::<i16>().ok();
                        row.update(|r| r.year = year);
                        save.dispatch(UpdateEntry { entry: row.get() });
                    }
                />
            </td>
        </tr>
    }
}
