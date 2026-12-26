use leptos::prelude::*;

use crate::{
    api::admin::entries::list_entries,
    components::{AdminLogout, CsvUpload, RequireLogin, RowEntry},
    database::entry::DatabaseEntry,
};

#[component]
pub fn AdminPage() -> impl IntoView {
    let entries = Resource::new(|| (), |_| list_entries());
    view! {
        <RequireLogin>
            <h1>"Admin view"</h1>
            <Suspense fallback=|| view!{ <p>"Loading Entries"</p>}>
                {move || entries.get().map(|r| match r {
                    Ok(rows) => view!{<EntryTable rows/>}.into_any(),
                    Err(_) => view!{<p class="error">"Could not load entries"</p>}.into_any()
            })}
            </Suspense>
            <CsvUpload/>
            <AdminLogout/>
        </RequireLogin>
    }
}

#[component]
fn EntryTable(rows: Vec<DatabaseEntry>) -> impl IntoView {
    let count = rows.len();

    view! {
        <div class="grid-wrapper">
            <table class="grid">
                <thead>
                    <tr>
                        <th>"Flavor"</th>
                        <th>"Shape"</th>
                        <th>"Logo"</th>
                        <th>"Origin"</th>
                        <th>"Design"</th>
                        <th>"Gem"</th>
                        <th>"Year"</th>
                    </tr>
                </thead>
                <tbody>
                    {rows.into_iter().map(|entry| view! {<RowEntry entry/> }).collect_view()}
                </tbody>
            </table>
        </div>
        <p class="grid-count">{format!("{count} Entries")}</p>
    }
}
