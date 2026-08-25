use leptos::prelude::*;

#[component]
pub fn Navbar(links: &'static [(&'static str, &'static str)]) -> impl IntoView {
    view! {

        <nav class="navbar">
            <ul class="navbar-list">
                <li class="navbar-logo">AMUdev</li>

                <li>
                    <ul class="navbar-links">
                        {links.
                            iter()
                            .map(|(label,target)| {
                                view! {
                                    <li>
                                        <a href=*target>{*label}</a>
                                    </li>
                                }
                            })
                        .collect_view()}
                    </ul>
                </li>
            </ul>
        </nav>
    }
}
