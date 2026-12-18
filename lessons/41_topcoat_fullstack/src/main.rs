use serde::{Deserialize, Serialize};
use std::sync::{Arc, RwLock};
use topcoat::{
    router::{Body, Method, Router, StatusCode, request::Request, to_bytes},
};

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Note {
    pub id: u64,
    pub title: String,
    pub category: String,
}

#[derive(Clone)]
pub struct NoteStore {
    notes: Arc<RwLock<Vec<Note>>>,
}

impl NoteStore {
    pub fn seeded() -> Self {
        Self {
            notes: Arc::new(RwLock::new(vec![
                Note {
                    id: 1,
                    title: "Zero-build SSR with view!".to_string(),
                    category: "views".to_string(),
                },
                Note {
                    id: 2,
                    title: "Module routing & module_param!".to_string(),
                    category: "routing".to_string(),
                },
                Note {
                    id: 3,
                    title: "Reactive signals $(...) & shards".to_string(),
                    category: "runtime".to_string(),
                },
            ])),
        }
    }

    pub fn list(&self) -> Vec<Note> {
        self.notes.read().expect("store lock poisoned").clone()
    }

    pub fn find(&self, id: u64) -> Option<Note> {
        self.notes
            .read()
            .expect("store lock poisoned")
            .iter()
            .find(|note| note.id == id)
            .cloned()
    }

    pub fn add(&self, title: String, category: String) -> Note {
        let mut guard = self.notes.write().expect("store lock poisoned");
        let next_id = guard.iter().map(|n| n.id).max().unwrap_or(0) + 1;
        let note = Note {
            id: next_id,
            title,
            category,
        };
        guard.push(note.clone());
        note
    }
}

#[derive(Debug, Deserialize)]
pub struct CreateNoteInput {
    pub title: String,
    pub category: String,
}

mod app {
    use super::{Note, NoteStore};
    use topcoat::{
        Result,
        asset::{
            AssetBundle, AssetConfig, MANIFEST_VERSION, Manifest, ManifestEntry,
            RouterBuilderAssetExt,
        },
        context::{Cx, context},
        router::{
            Router, RouterBuilderDiscoverExt, Slot, href, layout, module_router, page,
        },
        runtime::{Event, RuntimeLayer, SCRIPT, link, procedure, script, shard, signal},
        view::{View, component, view},
    };

    fn resolve_assets() -> AssetConfig {
        if let Ok(bundle) = AssetBundle::load() {
            return AssetConfig::serve(bundle);
        }
        // Fallback catalog so standalone `cargo run` / `cargo test` can render `script()`
        // without an external `assets/manifest.toml` produced by Topcoat's asset bundler.
        let manifest = Manifest {
            version: MANIFEST_VERSION,
            assets: vec![ManifestEntry {
                id: SCRIPT.id(),
                file: "runtime.js".to_string(),
                hash: "dev".to_string(),
                content_type: "text/javascript; charset=utf-8".to_string(),
            }],
        };
        AssetConfig::hosted_at("/_topcoat/assets", manifest)
    }

    pub fn router(store: NoteStore) -> Router {
        module_router!()
            .discover()
            .with(store)
            .assets(resolve_assets())
            .layer(RuntimeLayer::new())
            .build()
    }

    #[layout]
    async fn root_layout(cx: &Cx, slot: Slot<'_>) -> Result<impl View> {
        let _ = cx;
        Ok(view! {
            <!DOCTYPE html>
            <html lang="en">
                <head>
                    <meta charset="utf-8">
                    <title>"Lesson 41: Topcoat Fullstack Notes"</title>
                    script()
                </head>
                <body>
                    <header>
                        <nav>
                            link(href: href!(home), "All Notes")
                        </nav>
                    </header>
                    <main>
                        (slot)
                    </main>
                </body>
            </html>
        })
    }

    #[component]
    async fn note_card(cx: &Cx, id: u64, title: &str, category: &str) -> Result<impl View> {
        let _ = cx;
        use notes::note_id;
        Ok(view! {
            <article class="note-card" data-note-id=(id)>
                <h3>
                    link(href: href!(note_id::detail, note_id: id), (title))
                </h3>
                <span class="tag">(category)</span>
            </article>
        })
    }

    #[shard]
    async fn filtered_notes(cx: &Cx, query: String) -> Result<impl View> {
        let store = context::<NoteStore>(cx);
        let needle = query.trim().to_lowercase();
        let matching: Vec<Note> = store
            .list()
            .into_iter()
            .filter(|note| {
                needle.is_empty()
                    || note.title.to_lowercase().contains(&needle)
                    || note.category.to_lowercase().contains(&needle)
            })
            .collect();

        Ok(view! {
            <section class="notes-list">
                if matching.is_empty() {
                    <p>"No notes match that filter."</p>
                } else {
                    for note in matching {
                        note_card(id: note.id, title: &note.title, category: &note.category)
                    }
                }
            </section>
        })
    }

    #[procedure]
    async fn create_quick_note(cx: &Cx, title: String) -> Result<usize> {
        let store = context::<NoteStore>(cx);
        let clean = title.trim();
        if !clean.is_empty() {
            store.add(clean.to_string(), "quick".to_string());
        }
        Ok(store.list().len())
    }

    #[page]
    pub async fn home(cx: &Cx) -> Result<impl View> {
        let likes = signal(cx, || 0usize);
        let filter = signal(cx, String::new);
        let quick_count = signal(cx, || context::<NoteStore>(cx).list().len());

        Ok(view! {
            <section class="hero">
                <h1>"Topcoat Full-Stack Rust"</h1>
                <p>"Total stored notes: " $(quick_count.get())</p>
                <div class="controls">
                    <button @click=$(|_e| likes.increment())>
                        "Applause (" $(likes.get()) ")"
                    </button>
                    <button @click=$(async |_e| {
                        let total = create_quick_note("Client-triggered server note".to_owned()).await;
                        quick_count.set(total);
                    })>
                        "Add Quick Note (Procedure)"
                    </button>
                </div>
                <label>
                    "Filter notes: "
                    <input
                        type="text"
                        placeholder="Search views, routing, runtime..."
                        :value=$(filter.get())
                        @input=$(|e: Event| filter.set(e.target.value))
                    >
                </label>
            </section>
            filtered_notes(query: $(filter.get()))
        })
    }

    pub mod notes {
        pub mod note_id {
            use super::super::{NoteStore, home};
            use topcoat::{
                Result,
                context::{Cx, context},
                router::{StatusCode, href, module_param, page},
                runtime::link,
                view::{View, view},
            };

            module_param!(pub note_id: u64 else bad_request);

            #[page]
            pub async fn detail(cx: &Cx) -> Result<impl View> {
                let id = *note_id(cx)?;
                let store = context::<NoteStore>(cx);
                let maybe_note = store.find(id);

                Ok(view! {
                    <section class="note-detail">
                        if let Some(note) = maybe_note {
                            <h1>(note.title)</h1>
                            <p>"ID: " (note.id) " | Category: " (note.category)</p>
                        } else {
                            <h1>"Note not found"</h1>
                            <p>"Status context would map missing ID " (id) " (" (StatusCode::NOT_FOUND.as_u16()) ")"</p>
                        }
                        link(href: href!(home), "Back to all notes")
                    </section>
                })
            }
        }
    }

    pub mod api {
        pub mod notes {
            use super::super::super::{CreateNoteInput, Note, NoteStore};
            use topcoat::{
                Result,
                context::{Cx, context},
                router::{StatusCode, content::Json, route},
            };

            #[route(GET)]
            async fn list(cx: &Cx) -> Result<Json<Vec<Note>>> {
                let store = context::<NoteStore>(cx);
                Ok(Json(store.list()))
            }

            #[route(POST)]
            async fn create(
                cx: &Cx,
                Json(input): Json<CreateNoteInput>,
            ) -> Result<(StatusCode, Json<Note>)> {
                let store = context::<NoteStore>(cx);
                let note = store.add(input.title, input.category);
                Ok((StatusCode::CREATED, Json(note)))
            }
        }
    }
}

pub fn build_router(store: NoteStore) -> Router {
    app::router(store)
}

async fn send_request(
    router: &Router,
    method: Method,
    uri: &str,
    json_body: Option<&str>,
) -> (StatusCode, String) {
    let mut builder = Request::builder().method(method).uri(uri);
    let body = match json_body {
        Some(raw) => {
            builder = builder.header("content-type", "application/json");
            Body::from(raw.to_string())
        }
        None => Body::empty(),
    };
    let request = builder.body(body).expect("valid HTTP request");
    let response = router.handle(request).await;
    let status = response.status();
    let bytes = to_bytes(response.into_body(), 1024 * 1024)
        .await
        .expect("read response body");
    let text = String::from_utf8_lossy(&bytes).into_owned();
    (status, text)
}

async fn guided_tour() {
    println!("=== Lesson 41: Full-Stack Rust with Topcoat ===\n");
    println!("Building app::router() via module_router!() with RuntimeLayer...\n");

    let store = NoteStore::seeded();
    let router = build_router(store);

    let (home_status, home_html) = send_request(&router, Method::GET, "/", None).await;
    println!("1) GET / -> {home_status}");
    println!("   SSR HTML length: {} bytes", home_html.len());
    println!(
        "   Contains layout + reactive expression/card: {}\n",
        home_html.contains("Topcoat Full-Stack Rust")
            && home_html.contains("Zero-build SSR with view!")
    );

    let (detail_status, detail_html) = send_request(&router, Method::GET, "/notes/2", None).await;
    println!("2) GET /notes/2 -> {detail_status}");
    println!(
        "   Contains parameter-resolved note title: {}\n",
        detail_html.contains("Module routing &amp; module_param!")
    );

    let (bad_id_status, _) = send_request(&router, Method::GET, "/notes/not-a-number", None).await;
    println!("3) GET /notes/not-a-number -> {bad_id_status} (rejected by module_param!)\n");

    let (list_status, list_json) = send_request(&router, Method::GET, "/api/notes", None).await;
    println!("4) GET /api/notes -> {list_status}");
    println!("   JSON: {list_json}\n");

    let payload = r#"{"title":"Ship SSR + JSON from one binary","category":"architecture"}"#;
    let (create_status, created_json) =
        send_request(&router, Method::POST, "/api/notes", Some(payload)).await;
    println!("5) POST /api/notes -> {create_status}");
    println!("   Created: {created_json}\n");

    let (missing_status, _) = send_request(&router, Method::GET, "/does-not-exist", None).await;
    println!("6) GET /does-not-exist -> {missing_status}\n");

    println!("Tip: Run with `--serve` to start the live HTTP server on http://127.0.0.1:3000:");
    println!("     cargo run -p topcoat_fullstack -- --serve");
}

#[tokio::main]
async fn main() {
    let serve = std::env::args().any(|arg| arg == "--serve");
    if serve {
        let store = NoteStore::seeded();
        let router = build_router(store);
        let addr = std::env::var("PORT")
            .map(|p| format!("http://127.0.0.1:{p}"))
            .unwrap_or_else(|_| "http://127.0.0.1:3000".to_string());
        println!("Topcoat server listening on {addr} ...");
        topcoat::start(router).await.expect("server failed");
    } else {
        guided_tour().await;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn strip_html_comments(html: &str) -> String {
        let mut out = String::with_capacity(html.len());
        let mut rest = html;
        while let Some(start) = rest.find("<!--") {
            out.push_str(&rest[..start]);
            match rest[start + 4..].find("-->") {
                Some(end) => rest = &rest[start + 4 + end + 3..],
                None => {
                    rest = "";
                    break;
                }
            }
        }
        out.push_str(rest);
        out
    }

    #[tokio::test]
    async fn home_page_renders_layout_components_and_shard_content() {
        let router = build_router(NoteStore::seeded());
        let (status, html) = send_request(&router, Method::GET, "/", None).await;
        let visible = strip_html_comments(&html);

        assert_eq!(status, StatusCode::OK);
        assert!(html.contains("<!DOCTYPE html>"));
        assert!(html.contains("<title>Lesson 41: Topcoat Fullstack Notes</title>"));
        assert!(html.contains("<!--::topcoat::signal("));
        assert!(html.contains("<!--::topcoat::shard::start("));
        assert!(html.contains("data-topcoat-on:click="));
        assert!(html.contains("data-topcoat-bind:value="));
        assert!(visible.contains("Topcoat Full-Stack Rust"));
        assert!(visible.contains("Zero-build SSR with view!"));
        assert!(visible.contains("Module routing &amp; module_param!"));
        assert!(visible.contains("Applause (0)"));
        assert!(visible.contains("Total stored notes: 3"));
    }

    #[tokio::test]
    async fn dynamic_note_route_resolves_and_validates_param() {
        let router = build_router(NoteStore::seeded());

        let (ok_status, ok_html) = send_request(&router, Method::GET, "/notes/1", None).await;
        assert_eq!(ok_status, StatusCode::OK);
        assert!(ok_html.contains("Zero-build SSR with view!"));
        assert!(ok_html.contains("ID: 1 | Category: views"));

        let (missing_id_status, missing_id_html) =
            send_request(&router, Method::GET, "/notes/999", None).await;
        assert_eq!(missing_id_status, StatusCode::OK);
        assert!(missing_id_html.contains("Note not found"));

        let (bad_status, _) = send_request(&router, Method::GET, "/notes/abc", None).await;
        assert_eq!(bad_status, StatusCode::BAD_REQUEST);
    }

    #[tokio::test]
    async fn json_api_lists_and_creates_notes_with_shared_store() {
        let router = build_router(NoteStore::seeded());

        let (status, body) = send_request(&router, Method::GET, "/api/notes", None).await;
        assert_eq!(status, StatusCode::OK);
        let initial: Vec<Note> = serde_json::from_str(&body).unwrap();
        assert_eq!(initial.len(), 3);

        let payload = r#"{"title":"Explore #[procedure]","category":"runtime"}"#;
        let (create_status, create_body) =
            send_request(&router, Method::POST, "/api/notes", Some(payload)).await;
        assert_eq!(create_status, StatusCode::CREATED);
        let created: Note = serde_json::from_str(&create_body).unwrap();
        assert_eq!(created.id, 4);
        assert_eq!(created.title, "Explore #[procedure]");

        let (_, after_home) = send_request(&router, Method::GET, "/", None).await;
        let visible = strip_html_comments(&after_home);
        assert!(visible.contains("Explore #[procedure]"));
        assert!(visible.contains("Total stored notes: 4"));
    }

    #[tokio::test]
    async fn unknown_routes_and_methods_return_404_and_405() {
        let router = build_router(NoteStore::seeded());

        let (missing_status, _) = send_request(&router, Method::GET, "/nope", None).await;
        assert_eq!(missing_status, StatusCode::NOT_FOUND);

        let (method_status, _) = send_request(&router, Method::DELETE, "/api/notes", None).await;
        assert_eq!(method_status, StatusCode::METHOD_NOT_ALLOWED);
    }
}
