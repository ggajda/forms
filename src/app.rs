use topcoat::{
    Result,
    asset::{AssetBundle, RouterBuilderAssetExt, asset},
    context::Cx,
    font::{Font, fontsource::fontsource_font},
    router::{Router, RouterBuilderDiscoverExt, Slot, layout},
    tailwind,
    view::{View, view},
};

/// The Geist font family, loaded from Fontsource.
const GEIST: Font = fontsource_font!(GEIST, weight: [400, 700], style: Normal);

/// Builds the application's router.
pub fn router() -> Router {
    // Every page and layout in the application, at the paths in their attributes.
    Router::builder()
        .discover()
        .assets(AssetBundle::load().unwrap())
        .build()
}

#[layout("/")]
async fn root(cx: &Cx, slot: Slot<'_>) -> Result<impl View> {
    Ok(view! {
        <!DOCTYPE html>
        <html lang="en">
            <head>
                <meta charset="utf-8">
                <meta name="viewport" content="width=device-width, initial-scale=1.0">
                <title>"forms"</title>
                <link rel="stylesheet" href=(tailwind::stylesheet!())>
                // JavaScript
                <script defer="" src=(asset!("assets/js/helper.js"))></script>
                // Alpine.js
                <script
                    defer=""
                    src="https://cdn.jsdelivr.net/npm/alpinejs@3.17.5/dist/cdn.min.js"
                ></script>
                // Htmx
                <script
                    defer=""
                    src="https://cdn.jsdelivr.net/npm/htmx.org@2.0.11/dist/htmx.min.js"
                    integrity="sha384-2OatzQy1H+Zd/IIrjr1TcuDGqLXeHhbooAyJY1KdQMKnr4LZ22k31GBLdYKHmVjg"
                    crossorigin="anonymous"
                ></script>
                topcoat::font::link(font: GEIST)
                topcoat::dev::script()
            </head>
            <body class="bg-gray-400 m-10">(slot)</body>
        </html>
    })
}
