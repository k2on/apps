//! An Ark app in a desktop window, drawn by iced.
//!
//! An app's `main` hands it the page each route shows, and it opens a
//! window at the app's first page:
//!
//! ```ignore
//! ark_router::routes! {
//!     pub enum Route in "src/app";
//! }
//!
//! fn main() {
//!     ark_platform_iced::run(Route::view);
//! }
//! ```
//!
//! For now a page is drawn as it is: what it says back (`M`) is taken and
//! nothing comes of it, so an app with state is still hosted by arkui's
//! desktop host.
use ark_app::view::View;
use ark_router::Routable;

/// The window at `R`'s first page, `page` drawing each; returns when it
/// is closed.
pub fn run<R, M>(page: fn(&R) -> View<M>)
where
    R: Routable + 'static,
    M: Clone + Send + std::fmt::Debug + 'static,
{
    arkui::renderer::choose();
    arkui::theme::install(arkui::theme::Palette::of(&arkui::tokens::in_accent(None)));
    arkui::motion::reduced();
    let title = std::env::current_exe()
        .ok()
        .and_then(|p| p.file_stem().map(|s| s.to_string_lossy().into_owned()))
        .unwrap_or_default();
    let result = iced::application(move || Window { route: R::home(), page }, Window::update, Window::view)
        .title(move |_: &Window<R, M>| title.clone())
        .font(arkui::hero::FIRA_SANS_BOLD)
        .font(arkui::fonts::FIRA_MONO)
        .run();
    if let Err(e) = result {
        eprintln!("{e}");
        std::process::exit(1);
    }
}

/// The window: the route shown, and how a route is drawn.
struct Window<R, M> {
    route: R,
    page: fn(&R) -> View<M>,
}

impl<R: Routable + 'static, M: Clone + 'static> Window<R, M> {
    fn update(&mut self, _said: M) {}

    fn view(&self) -> iced::Element<'_, M> {
        arkui::view::element((self.page)(&self.route))
    }
}
