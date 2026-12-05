use crate::api::{handlers, AppState};
use crate::service::reader_background_service::MAX_READER_BACKGROUND_BYTES;
use axum::{
    extract::DefaultBodyLimit,
    routing::{any, get, post},
    Router,
};
use std::path::PathBuf;
use tower_http::cors::CorsLayer;
use tower_http::request_id::{MakeRequestUuid, PropagateRequestIdLayer, SetRequestIdLayer};
use tower_http::services::ServeDir;
use tower_http::trace::TraceLayer;

const AI_BOOK_MEMORY_ROUTE: &str = "/reader3/ai/book/memory";
const AI_BOOK_CHAPTER_MEMORY_ROUTE: &str = "/reader3/ai/book/chapter-memory";
const AI_BOOK_MEMORY_RESET_ROUTE: &str = "/reader3/ai/book/memory/reset";
const AI_BOOK_ENABLED_ROUTE: &str = "/reader3/ai/book/enabled";
const AI_BOOK_CHAPTER_GENERATE_ROUTE: &str = "/reader3/ai/book/chapter-memory/generate";
const AI_BOOK_MAP_GENERATE_ROUTE: &str = "/reader3/ai/book/map/generate";
const AI_BOOK_CATCHUP_START_ROUTE: &str = "/reader3/ai/book/catchup/start";
const AI_BOOK_CATCHUP_STATUS_ROUTE: &str = "/reader3/ai/book/catchup/status";
const AI_BOOK_CATCHUP_CANCEL_ROUTE: &str = "/reader3/ai/book/catchup/cancel";
const AI_MODEL_CONFIG_ROUTE: &str = "/reader3/ai/model/config";
const AI_CHAPTER_SUMMARY_ROUTE: &str = "/reader3/ai/chapter-summary";
const AI_CHAPTER_SUMMARY_GENERATE_ROUTE: &str = "/reader3/ai/chapter-summary/generate";
const AI_CHAPTER_SUMMARY_CONFIG_ROUTE: &str = "/reader3/ai/chapter-summary/config";
const AI_PROXY_ROUTE: &str = "/reader3/ai/proxy";
const AI_PROXY_IMAGE_ROUTE: &str = "/reader3/ai/proxy/image";
const AZURE_TTS_ROUTE: &str = "/reader3/tts/azure";
const READER_BACKGROUND_ROUTE: &str = "/reader3/reader-background";
const READER_BACKGROUND_IMAGE_ROUTE: &str = "/reader3/reader-background/image";
const READER_BACKGROUND_SETTINGS_ROUTE: &str = "/reader3/reader-background/settings";

pub fn build_router(state: AppState) -> Router {
    let api = Router::new()
        .route("/health", get(handlers::health))
        .route(
            "/reader3/getBookSource",
            get(handlers::get_book_source).post(handlers::get_book_source),
        )
        .route(
            "/reader3/getBookSources",
            get(handlers::get_book_sources).post(handlers::get_book_sources),
        )
        .route(
            "/reader3/getDefaultBookSourceOwner",
            get(handlers::get_default_book_source_owner),
        )
        .route(
            "/reader3/loginBookSource",
            post(handlers::login_book_source),
        )
        .route(
            "/reader3/bookSourceLoginAction",
            post(handlers::execute_book_source_login_action),
        )
        .route(
            "/reader3/getExploreKinds",
            post(handlers::get_explore_kinds),
        )
        .route(
            "/reader3/testBookSources",
            post(handlers::test_book_sources),
        )
        .route(
            "/reader3/deleteInvalidBookSources",
            post(handlers::delete_invalid_book_sources),
        )
        .route("/reader3/bookSourceProxy", any(handlers::book_source_proxy))
        .route(
            "/reader3/bookSourceClientLog",
            any(handlers::book_source_client_log),
        )
        .route("/reader3/saveBookSource", post(handlers::save_book_source))
        .route(
            "/reader3/saveBookSources",
            post(handlers::save_book_sources),
        )
        .route(
            "/reader3/deleteBookSource",
            post(handlers::delete_book_source),
        )
        .route(
            "/reader3/deleteBookSources",
            post(handlers::delete_book_sources),
        )
        .route(
            "/reader3/deleteAllBookSources",
            post(handlers::delete_all_book_sources),
        )
        .route(
            "/reader3/setAsDefaultBookSources",
            post(handlers::set_as_default_book_sources),
        )
        .route(
            "/reader3/readRemoteSourceFile",
            post(handlers::read_remote_source_file),
        )
        .route("/reader3/readSourceFile", post(handlers::read_source_file))
        .route(
            "/reader3/searchBook",
            get(handlers::search_book).post(handlers::search_book),
        )
        .route(
            "/reader3/exploreBook",
            get(handlers::explore_book).post(handlers::explore_book),
        )
        .route(
            "/reader3/exploreBookGlobal",
            post(handlers::explore_book_global),
        )
        .route(
            "/reader3/searchBookMulti",
            get(handlers::search_book_multi).post(handlers::search_book_multi),
        )
        .route("/reader3/getBookshelf", get(handlers::get_bookshelf))
        .route(
            "/reader3/getShelfBook",
            get(handlers::get_shelf_book).post(handlers::get_shelf_book),
        )
        .route(
            "/reader3/getShelfBookWithCacheInfo",
            get(handlers::get_shelf_book_with_cache_info),
        )
        .route(
            "/reader3/getBookGroups",
            get(handlers::get_book_groups).post(handlers::get_book_groups),
        )
        .route("/reader3/saveBookGroup", post(handlers::save_book_group))
        .route(
            "/reader3/saveBookGroupOrder",
            post(handlers::save_book_group_order),
        )
        .route(
            "/reader3/deleteBookGroup",
            post(handlers::delete_book_group),
        )
        .route(
            "/reader3/saveBookGroupId",
            post(handlers::save_book_group_id),
        )
        .route(
            "/reader3/addBookGroupMulti",
            post(handlers::add_book_group_multi),
        )
        .route(
            "/reader3/removeBookGroupMulti",
            post(handlers::remove_book_group_multi),
        )
        .route("/reader3/uploadTxtBook", post(handlers::upload_txt_book))
        .route("/reader3/uploadEpubBook", post(handlers::upload_epub_book))
        .route("/reader3/uploadMobiBook", post(handlers::upload_mobi_book))
        .route("/reader3/uploadPdfBook", post(handlers::upload_pdf_book))
        .route("/reader3/saveBook", post(handlers::save_book))
        .route("/reader3/saveBooks", post(handlers::save_books))
        .route("/reader3/setBookSource", post(handlers::set_book_source))
        .route("/reader3/deleteBook", post(handlers::delete_book))
        .route("/reader3/deleteBooks", post(handlers::delete_books))
        .route(
            "/reader3/saveBookProgress",
            post(handlers::save_book_progress),
        )
        .route(
            "/reader3/getBookInfo",
            get(handlers::get_book_info).post(handlers::get_book_info),
        )
        .route(
            "/reader3/getChapterList",
            get(handlers::get_chapter_list).post(handlers::get_chapter_list),
        )
        .route(
            "/reader3/getBookContent",
            get(handlers::get_book_content).post(handlers::get_book_content),
        )
        .route(
            "/reader3/deleteBookCache",
            post(handlers::delete_book_cache),
        )
        .route(
            "/reader3/getInvalidBookSources",
            post(handlers::get_invalid_book_sources),
        )
        .route(
            "/reader3/cacheBookSSE",
            get(handlers::cache_book_sse).post(handlers::cache_book_sse),
        )
        .route(
            "/reader3/searchBookMultiSSE",
            get(handlers::search_book_multi_sse),
        )
        .route(
            "/reader3/searchBookSourceSSE",
            get(handlers::search_book_source_sse),
        )
        .route(
            "/reader3/getAvailableBookSource",
            get(handlers::get_available_book_source).post(handlers::get_available_book_source),
        )
        .route(
            "/reader3/getAvailableBookSourceSSE",
            get(handlers::get_available_book_source_sse),
        )
        .route(
            "/reader3/bookSourceDebugSSE",
            get(handlers::book_source_debug_sse),
        )
        .route("/reader3/cover", get(handlers::get_book_cover))
        .route("/reader3/getRssSources", get(handlers::get_rss_sources))
        .route("/reader3/saveRssSource", post(handlers::save_rss_source))
        .route("/reader3/saveRssSources", post(handlers::save_rss_sources))
        .route(
            "/reader3/deleteRssSource",
            post(handlers::delete_rss_source),
        )
        .route(
            "/reader3/deleteRssSources",
            post(handlers::delete_rss_sources),
        )
        .route(
            "/reader3/readRemoteRssSourceFile",
            post(handlers::read_remote_rss_source_file),
        )
        .route(
            "/reader3/readRssSourceFile",
            post(handlers::read_rss_source_file),
        )
        .route(
            "/reader3/getRssArticles",
            get(handlers::get_rss_articles).post(handlers::get_rss_articles),
        )
        .route(
            "/reader3/getRssContent",
            get(handlers::get_rss_content).post(handlers::get_rss_content),
        )
        .route("/reader3/getBookmarks", get(handlers::get_bookmarks))
        .route("/reader3/saveBookmark", post(handlers::save_bookmark))
        .route("/reader3/saveBookmarks", post(handlers::save_bookmarks))
        .route("/reader3/deleteBookmark", post(handlers::delete_bookmark))
        .route("/reader3/deleteBookmarks", post(handlers::delete_bookmarks))
        .route(AI_BOOK_MEMORY_ROUTE, get(handlers::get_ai_book_memory))
        .route(
            AI_BOOK_CHAPTER_MEMORY_ROUTE,
            get(handlers::get_ai_book_chapter_memory),
        )
        .route(
            AI_BOOK_MEMORY_RESET_ROUTE,
            post(handlers::reset_ai_book_memory),
        )
        .route(AI_BOOK_ENABLED_ROUTE, post(handlers::set_ai_book_enabled))
        .route(
            AI_BOOK_CHAPTER_GENERATE_ROUTE,
            post(handlers::generate_ai_book_chapter_memory),
        )
        .route(
            AI_BOOK_MAP_GENERATE_ROUTE,
            post(handlers::generate_ai_book_map),
        )
        .route(
            AI_BOOK_CATCHUP_START_ROUTE,
            post(handlers::start_ai_book_catchup),
        )
        .route(
            AI_BOOK_CATCHUP_STATUS_ROUTE,
            get(handlers::get_ai_book_catchup_status),
        )
        .route(
            AI_BOOK_CATCHUP_CANCEL_ROUTE,
            post(handlers::cancel_ai_book_catchup),
        )
        .route(
            AI_MODEL_CONFIG_ROUTE,
            get(handlers::get_ai_model_config).post(handlers::save_ai_model_config),
        )
        .route(AI_CHAPTER_SUMMARY_ROUTE, get(handlers::get_chapter_summary))
        .route(
            AI_CHAPTER_SUMMARY_GENERATE_ROUTE,
            post(handlers::generate_chapter_summary),
        )
        .route(
            AI_CHAPTER_SUMMARY_CONFIG_ROUTE,
            get(handlers::get_chapter_summary_config).post(handlers::save_chapter_summary_config),
        )
        .route(AI_PROXY_ROUTE, post(handlers::ai_proxy))
        .route(AI_PROXY_IMAGE_ROUTE, post(handlers::ai_proxy_image))
        .route(AZURE_TTS_ROUTE, post(handlers::azure_tts))
        .route(
            READER_BACKGROUND_ROUTE,
            get(handlers::get_reader_background)
                .post(handlers::upload_reader_background)
                .delete(handlers::delete_reader_background)
                .layer(DefaultBodyLimit::max(
                    MAX_READER_BACKGROUND_BYTES + 1024 * 1024,
                )),
        )
        .route(
            READER_BACKGROUND_IMAGE_ROUTE,
            get(handlers::get_reader_background_image),
        )
        .route(
            READER_BACKGROUND_SETTINGS_ROUTE,
            post(handlers::update_reader_background_settings),
        )
        .route("/reader3/getReplaceRules", get(handlers::get_replace_rules))
        .route(
            "/reader3/saveReplaceRule",
            post(handlers::save_replace_rule),
        )
        .route(
            "/reader3/saveReplaceRules",
            post(handlers::save_replace_rules),
        )
        .route(
            "/reader3/deleteReplaceRule",
            post(handlers::delete_replace_rule),
        )
        .route(
            "/reader3/deleteReplaceRules",
            post(handlers::delete_replace_rules),
        )
        .route(
            "/reader3/getWebdavFileList",
            get(handlers::get_webdav_file_list),
        )
        .route("/reader3/getWebdavFile", get(handlers::get_webdav_file))
        .route(
            "/reader3/uploadFileToWebdav",
            post(handlers::upload_file_to_webdav),
        )
        .route(
            "/reader3/deleteWebdavFile",
            post(handlers::delete_webdav_file),
        )
        .route(
            "/reader3/deleteWebdavFileList",
            post(handlers::delete_webdav_file_list),
        )
        .route("/reader3/webdav/*path", any(handlers::webdav_handler))
        .route("/reader3/login", post(handlers::login))
        .route("/reader3/logout", post(handlers::logout))
        .route("/reader3/getUserInfo", get(handlers::get_user_info))
        .route(
            "/reader3/getVersionUpdate",
            get(handlers::get_version_update),
        )
        .route(
            "/reader3/dismissVersionUpdate",
            post(handlers::dismiss_version_update),
        )
        .route("/reader3/saveUserConfig", post(handlers::save_user_config))
        .route("/reader3/getUserConfig", get(handlers::get_user_config))
        .route("/reader3/getUserList", get(handlers::get_user_list))
        .route("/reader3/deleteUsers", post(handlers::delete_users))
        .route("/reader3/addUser", post(handlers::add_user))
        .route("/reader3/resetPassword", post(handlers::reset_password))
        .route("/reader3/changePassword", post(handlers::change_password))
        .route("/reader3/updateUser", post(handlers::update_user))
        .route("/reader3/uploadFile", post(handlers::upload_file))
        .route("/reader3/deleteFile", post(handlers::delete_file))
        .route("/reader3/getTxtTocRules", get(handlers::get_txt_toc_rules))
        .with_state(state.clone());

    let web_root = state.config.web_root.clone();
    let assets_root = state.config.assets_dir.clone();
    let web_assets_root = PathBuf::from(&web_root).join("assets");

    let static_web = Router::new()
        .nest_service(
            "/assets",
            ServeDir::new(web_assets_root).not_found_service(ServeDir::new(assets_root)),
        )
        .fallback_service(ServeDir::new(web_root));

    Router::new()
        .merge(api)
        .merge(static_web)
        .layer(CorsLayer::very_permissive())
        .merge(handlers::kindle::routes().with_state(state))
        .layer(DefaultBodyLimit::max(100 * 1024 * 1024))
        .layer(TraceLayer::new_for_http())
        .layer(PropagateRequestIdLayer::x_request_id())
        .layer(SetRequestIdLayer::x_request_id(MakeRequestUuid::default()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app::config::AppConfig;
    use crate::service::ai_book_catchup_service::AiBookCatchupService;
    use crate::service::ai_book_generation_service::AiBookGenerationService;
    use crate::service::ai_book_service::AiBookService;
    use crate::service::ai_model_service::AiModelService;
    use crate::service::book_group_service::BookGroupService;
    use crate::service::book_service::BookService;
    use crate::service::book_source_service::BookSourceService;
    use crate::service::chapter_summary_service::ChapterSummaryService;
    use crate::service::json_document_service::JsonDocumentService;
    use crate::service::local_epub_book::LocalEpubBookService;
    use crate::service::local_mobi_book::LocalMobiBookService;
    use crate::service::local_pdf_book::LocalPdfBookService;
    use crate::service::local_txt_book::LocalTxtBookService;
    use crate::service::update_service::UpdateService;
    use crate::service::user_service::UserService;
    use crate::storage::cache::file_cache::FileCache;
    use crate::storage::db;
    use crate::storage::db::repo::BookSourceRepo;
    use crate::util::crypto::random_string;
    use reqwest::{Client, Method, StatusCode};
    use std::path::PathBuf;
    use std::sync::Arc;

    async fn create_test_state() -> (AppState, PathBuf) {
        let dir = std::env::temp_dir().join(format!("reader-ai-book-router-{}", random_string(8)));
        std::fs::create_dir_all(&dir).unwrap();
        let database_url = format!("sqlite:{}?mode=rwc", dir.join("reader.db").display());
        let pool = db::init_pool(&database_url).await.unwrap();
        let cfg = AppConfig {
            storage_dir: dir.to_string_lossy().to_string(),
            assets_dir: dir.join("assets").to_string_lossy().to_string(),
            web_root: dir.join("web").to_string_lossy().to_string(),
            database_url,
            ..AppConfig::default()
        };
        let http =
            crate::crawler::http_client::HttpClient::new(cfg.request_timeout_secs, None).unwrap();
        let parser = crate::parser::rule_engine::RuleEngine::new().unwrap();
        let cache = FileCache::new(format!("{}/cache", cfg.storage_dir));
        let book_service = Arc::new(BookService::new(http, parser, cache, &cfg.storage_dir));
        let book_source_service = Arc::new(BookSourceService::new(
            BookSourceRepo::new(pool.clone()),
            &cfg.storage_dir,
        ));
        let local_txt_book_service = Arc::new(LocalTxtBookService::new(&cfg.storage_dir));
        let local_epub_book_service = Arc::new(LocalEpubBookService::new(&cfg.storage_dir));
        let local_mobi_book_service = Arc::new(LocalMobiBookService::new(&cfg.storage_dir));
        let local_pdf_book_service = Arc::new(LocalPdfBookService::new(&cfg.storage_dir));
        let json_document_service =
            Arc::new(JsonDocumentService::new(pool.clone(), &cfg.storage_dir));
        let user_service = Arc::new(UserService::new(cfg.clone(), pool.clone()));
        user_service.migrate_legacy_users_from_json().await.unwrap();
        let book_group_service = Arc::new(BookGroupService::new(json_document_service.clone()));
        let ai_model_service = Arc::new(AiModelService::new(
            json_document_service.clone(),
            &cfg.storage_dir,
        ));
        let ai_book_service = Arc::new(AiBookService::new(pool.clone(), &cfg.storage_dir));
        let ai_book_generation_service =
            Arc::new(AiBookGenerationService::new_with_ai_model_service(
                ai_book_service.clone(),
                book_service.clone(),
                book_source_service.clone(),
                local_txt_book_service.clone(),
                ai_model_service.clone(),
            ));
        let ai_book_catchup_service = Arc::new(AiBookCatchupService::new());
        let chapter_summary_service =
            Arc::new(ChapterSummaryService::new(json_document_service.clone()));
        let reader_background_service = Arc::new(
            crate::service::reader_background_service::ReaderBackgroundService::new(
                &cfg.storage_dir,
            ),
        );
        let update_service = Arc::new(
            UpdateService::new(
                json_document_service.clone(),
                cfg.request_timeout_secs,
                format!("v{}", env!("CARGO_PKG_VERSION")),
            )
            .unwrap(),
        );
        let state = AppState {
            config: cfg,
            book_service,
            book_source_service,
            user_service,
            book_group_service,
            local_txt_book_service,
            local_epub_book_service,
            local_mobi_book_service,
            local_pdf_book_service,
            json_document_service,
            ai_book_service,
            ai_book_generation_service,
            ai_book_catchup_service,
            ai_model_service,
            chapter_summary_service,
            reader_background_service,
            update_service,
        };
        (state, dir)
    }

    #[tokio::test]
    async fn kindle_progress_and_session_are_shared_safely_with_the_api() {
        let (state, dir) = create_test_state().await;
        let user = "kindletest";
        let password = "kindle-test-password";
        let account = state
            .user_service
            .login(user, password, false, None)
            .await
            .unwrap();
        let api_token = account["accessToken"].as_str().unwrap();
        let text = format!(
            "第一章 开始\n一行。\n第二章 后来\n保留换行\n<b>字面文本</b>\n{}第三章 最后\n结尾。",
            "章内分页内容。\n".repeat(60),
        );
        let book = state
            .local_txt_book_service
            .import_txt_book(user, "测试书籍.txt", text.as_bytes())
            .await
            .unwrap();
        state
            .book_service
            .save_book(user, book.clone())
            .await
            .unwrap();
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let base = format!("http://{}", listener.local_addr().unwrap());
        let server = tokio::spawn(async move {
            axum::serve(listener, build_router(state)).await.unwrap();
        });
        let client = Client::builder()
            .redirect(reqwest::redirect::Policy::none())
            .build()
            .unwrap();

        let shelf = format!("{base}/kindle");
        let login = format!("{shelf}/login");
        let response = client.get(&shelf).send().await.unwrap();
        assert_eq!(response.headers()["location"], "/kindle/login");
        let response = client
            .get(&login)
            .header("origin", "https://other.example")
            .send()
            .await
            .unwrap();
        assert!(response
            .headers()
            .get("access-control-allow-origin")
            .is_none());
        assert_eq!(response.headers()["cache-control"], "no-store");
        assert!(!response.headers()["set-cookie"]
            .to_str()
            .unwrap()
            .contains("Max-Age"));
        let guest_cookie = kindle_test_cookie(&response);
        let login_html = response.text().await.unwrap();
        assert!(login_html.contains("记住登录"));
        let login_csrf = kindle_test_field(&login_html, "csrf");
        let response = client
            .post(&login)
            .header("cookie", &guest_cookie)
            .form(&[
                ("username", user),
                ("password", password),
                ("csrf", "invalid"),
            ])
            .send()
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::FORBIDDEN);
        let response = client
            .post(&login)
            .header("cookie", &guest_cookie)
            .form(&[
                ("username", user),
                ("password", password),
                ("csrf", &login_csrf),
            ])
            .send()
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::SEE_OTHER);
        assert!(!response.headers()["set-cookie"]
            .to_str()
            .unwrap()
            .contains("Max-Age"));
        let response = client
            .post(&login)
            .header("cookie", &guest_cookie)
            .form(&[
                ("username", user),
                ("password", password),
                ("csrf", &login_csrf),
                ("remember", "1"),
            ])
            .send()
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::SEE_OTHER);
        let remember_header = response.headers()["set-cookie"].to_str().unwrap();
        assert!(remember_header.contains("Max-Age=2592000"));
        assert!(remember_header.contains("Expires="));
        let cookie = kindle_test_cookie(&response);
        assert_ne!(cookie, guest_cookie);
        let response = client
            .get(&shelf)
            .header("cookie", &cookie)
            .send()
            .await
            .unwrap();
        let html = response.text().await.unwrap();
        assert!(html.contains("测试书籍"));
        assert!(!html.contains(&book.book_url));
        assert!(!html.contains(&cookie));
        let path = html
            .split_once("href=\"/kindle/books/")
            .unwrap()
            .1
            .split('"')
            .next()
            .unwrap();
        let reader = format!("{shelf}/books/{path}");
        let logout_csrf = kindle_test_field(&html, "csrf");

        let save = |revision, index, position| {
            client.post(format!("{base}/reader3/saveBookProgress")).bearer_auth(api_token)
                .json(&serde_json::json!({"bookUrl": book.book_url, "index": index, "revision": revision, "position": position}))
        };
        let latest = || {
            client
                .get(format!("{base}/reader3/getShelfBook"))
                .bearer_auth(api_token)
                .query(&[("url", &book.book_url)])
        };
        let turn = |csrf: &str, revision: &str, index: &str| {
            client.post(&reader).header("cookie", &cookie).form(&[
                ("csrf", csrf),
                ("revision", revision),
                ("index", index),
            ])
        };
        let response: serde_json::Value =
            save(0, 1, 5300).send().await.unwrap().json().await.unwrap();
        assert_eq!(response["data"]["accepted"], true);
        // Repeated reads and TOC requests, including prefetch, keep chapter, position and revision.
        for url in [&reader, &reader, &format!("{reader}/toc")] {
            let response = client
                .get(url)
                .header("cookie", &cookie)
                .header("purpose", "prefetch")
                .send()
                .await
                .unwrap();
            assert_eq!(response.status(), StatusCode::OK);
            let html = response.text().await.unwrap();
            assert!(html.contains("第二章 后来"));
            assert_eq!(kindle_test_field(&html, "revision"), "1");
        }
        let html = client
            .get(&reader)
            .header("cookie", &cookie)
            .send()
            .await
            .unwrap()
            .text()
            .await
            .unwrap();
        assert!(html.contains("保留换行\n&lt;b&gt;字面文本&lt;/b&gt;"));
        let csrf = kindle_test_field(&html, "csrf");
        assert!(html.contains("class=\"chapter chapter-medium\""));
        let (_, after_at) = html.split_once("&amp;at=").unwrap();
        let (at, _) = after_at.split_once('"').unwrap();
        let second_page = format!("{reader}?chapter=1&at={at}");
        let html = client
            .get(&second_page)
            .header("cookie", &cookie)
            .send()
            .await
            .unwrap()
            .text()
            .await
            .unwrap();
        assert!(html.contains("上一页"));
        assert!(html.contains("下一页"));
        assert!(html.contains("class=\"page-nav page-nav-split\""));
        assert!(html.contains("第 2 /"));
        assert!(!html.contains("保留换行"));
        assert_eq!(kindle_test_field(&html, "revision"), "1");

        let font = |csrf: &str| {
            client
                .post(format!("{reader}/font"))
                .header("cookie", &cookie)
                .form(&[
                    ("csrf", csrf),
                    ("size", "largest"),
                    ("chapter", "1"),
                    ("at", at),
                ])
        };
        let response = font(&login_csrf).send().await.unwrap();
        assert_eq!(response.status(), StatusCode::FORBIDDEN);
        assert!(response.headers().get("set-cookie").is_none());
        let response = font(&csrf).send().await.unwrap();
        assert_eq!(response.status(), StatusCode::SEE_OTHER);
        assert_eq!(
            format!("{base}{}", response.headers()["location"].to_str().unwrap()),
            second_page
        );
        let font_cookie = kindle_test_cookie(&response);
        assert_eq!(font_cookie, "reader_kindle_font=largest");
        assert!(response.headers()["set-cookie"]
            .to_str()
            .unwrap()
            .contains("Max-Age=31536000"));
        let html = client
            .get(&second_page)
            .header("cookie", format!("{cookie}; {font_cookie}"))
            .send()
            .await
            .unwrap()
            .text()
            .await
            .unwrap();
        assert!(html.contains("class=\"chapter chapter-largest\" style=\"font-size:34px\""));
        assert_eq!(kindle_test_field(&html, "revision"), "1");

        let response = client
            .post(format!("{reader}/settings"))
            .header("cookie", format!("{cookie}; {font_cookie}"))
            .form(&[
                ("csrf", &csrf[..]),
                ("layout", "right"),
                ("chapter", "1"),
                ("at", at),
            ])
            .send()
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::SEE_OTHER);
        assert_eq!(
            format!("{base}{}", response.headers()["location"].to_str().unwrap()),
            second_page
        );
        let layout_cookie = kindle_test_cookie(&response);
        assert_eq!(layout_cookie, "reader_kindle_page_layout=right");
        let html = client
            .get(&second_page)
            .header(
                "cookie",
                format!("{cookie}; {font_cookie}; {layout_cookie}"),
            )
            .send()
            .await
            .unwrap()
            .text()
            .await
            .unwrap();
        assert!(html.contains("class=\"page-nav page-nav-right\""));
        assert!(html.contains("class=\"chapter chapter-largest\""));
        assert_eq!(kindle_test_field(&html, "revision"), "1");

        let response = turn(&login_csrf, "1", "2").send().await.unwrap();
        assert_eq!(response.status(), StatusCode::FORBIDDEN);
        let response = turn(&csrf, "1", "-1").send().await.unwrap();
        assert_eq!(response.status(), StatusCode::BAD_REQUEST);
        let snapshot: serde_json::Value = latest().send().await.unwrap().json().await.unwrap();
        assert_eq!(snapshot["data"]["durChapterIndex"], 1);
        assert_eq!(snapshot["data"]["durChapterPos"], 5300);
        assert_eq!(snapshot["data"]["progressRevision"], 1);

        let response = turn(&csrf, "1", "2").send().await.unwrap();
        assert_eq!(response.status(), StatusCode::SEE_OTHER);
        assert_eq!(
            response.headers()["location"],
            format!("/kindle/books/{path}").as_str()
        );
        let snapshot: serde_json::Value = latest().send().await.unwrap().json().await.unwrap();
        assert_eq!(snapshot["data"]["durChapterIndex"], 2);
        assert_eq!(snapshot["data"]["durChapterPos"], 0);
        assert_eq!(snapshot["data"]["progressRevision"], 2);

        let response: serde_json::Value =
            save(2, 0, 2100).send().await.unwrap().json().await.unwrap();
        assert_eq!(response["data"]["accepted"], true);
        let response = client
            .get(second_page)
            .header("cookie", &cookie)
            .send()
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::CONFLICT);
        assert!(response.text().await.unwrap().contains("继续最新进度"));
        let response = turn(&csrf, "1", "2").send().await.unwrap();
        assert_eq!(response.status(), StatusCode::CONFLICT);
        assert!(response.text().await.unwrap().contains("继续最新进度"));
        let snapshot: serde_json::Value = latest().send().await.unwrap().json().await.unwrap();
        assert_eq!(snapshot["data"]["durChapterIndex"], 0);
        assert_eq!(snapshot["data"]["durChapterPos"], 2100);
        assert_eq!(snapshot["data"]["progressRevision"], 3);

        let logout = format!("{shelf}/logout");
        let response = client
            .post(&logout)
            .header("cookie", &cookie)
            .form(&[("csrf", login_csrf)])
            .send()
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::FORBIDDEN);
        let response = client
            .post(logout)
            .header("cookie", &cookie)
            .form(&[("csrf", logout_csrf)])
            .send()
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::SEE_OTHER);
        assert!(response.headers()["set-cookie"]
            .to_str()
            .unwrap()
            .contains("Max-Age=0"));
        let response = client
            .get(&reader)
            .header("cookie", &cookie)
            .send()
            .await
            .unwrap();
        assert_eq!(response.headers()["location"], "/kindle/login");
        assert_eq!(latest().send().await.unwrap().status(), StatusCode::OK);

        server.abort();
        let _ = std::fs::remove_dir_all(dir);
    }

    fn kindle_test_cookie(response: &reqwest::Response) -> String {
        let header = response.headers()["set-cookie"].to_str().unwrap();
        assert!(header.contains("Path=/kindle; HttpOnly; SameSite=Lax"));
        header.split(';').next().unwrap().to_owned()
    }

    fn kindle_test_field(html: &str, name: &str) -> String {
        html.split_once(&format!("name=\"{name}\" value=\""))
            .unwrap()
            .1
            .split('"')
            .next()
            .unwrap()
            .to_owned()
    }

    #[tokio::test]
    async fn ai_book_v3_routes_are_registered_without_legacy_aliases() {
        let (state, dir) = create_test_state().await;
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        let server = tokio::spawn(async move {
            axum::serve(listener, build_router(state)).await.unwrap();
        });
        let client = Client::new();
        let base_url = format!("http://{}", addr);

        for (method, path) in [
            (Method::POST, "/reader3/saveAiBookMemory"),
            (Method::GET, "/reader3/getAiBookMemory"),
            (Method::POST, "/reader3/aiBookCatchup/pause"),
        ] {
            let response = client
                .request(method.clone(), format!("{base_url}{path}"))
                .send()
                .await
                .unwrap();
            assert!(matches!(
                response.status(),
                StatusCode::NOT_FOUND | StatusCode::METHOD_NOT_ALLOWED
            ));
        }

        for (method, path) in [
            (Method::GET, AI_BOOK_MEMORY_ROUTE),
            (Method::GET, AI_BOOK_CHAPTER_MEMORY_ROUTE),
            (Method::POST, AI_BOOK_MEMORY_RESET_ROUTE),
            (Method::POST, AI_BOOK_ENABLED_ROUTE),
            (Method::POST, AI_BOOK_CHAPTER_GENERATE_ROUTE),
            (Method::POST, AI_BOOK_MAP_GENERATE_ROUTE),
            (Method::POST, AI_BOOK_CATCHUP_START_ROUTE),
            (Method::GET, AI_BOOK_CATCHUP_STATUS_ROUTE),
            (Method::POST, AI_BOOK_CATCHUP_CANCEL_ROUTE),
            (Method::POST, AZURE_TTS_ROUTE),
        ] {
            let response = client
                .request(method.clone(), format!("{base_url}{path}"))
                .send()
                .await
                .unwrap();
            assert_ne!(response.status(), StatusCode::NOT_FOUND, "{method} {path}");
            assert_ne!(
                response.status(),
                StatusCode::METHOD_NOT_ALLOWED,
                "{method} {path}"
            );
        }

        let wrong_method_memory = client
            .request(Method::POST, format!("{base_url}{AI_BOOK_MEMORY_ROUTE}"))
            .send()
            .await
            .unwrap();
        assert_eq!(wrong_method_memory.status(), StatusCode::METHOD_NOT_ALLOWED);

        let wrong_method_enabled = client
            .request(Method::GET, format!("{base_url}{AI_BOOK_ENABLED_ROUTE}"))
            .send()
            .await
            .unwrap();
        assert_eq!(
            wrong_method_enabled.status(),
            StatusCode::METHOD_NOT_ALLOWED
        );

        server.abort();
        let _ = tokio::fs::remove_dir_all(dir).await;
    }

    #[tokio::test]
    async fn reader_background_routes_round_trip_image_and_settings() {
        let (state, dir) = create_test_state().await;
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        let server = tokio::spawn(async move {
            axum::serve(listener, build_router(state)).await.unwrap();
        });
        let client = Client::new();
        let base_url = format!("http://{}", addr);

        let empty = client
            .get(format!("{base_url}{READER_BACKGROUND_ROUTE}"))
            .send()
            .await
            .unwrap()
            .json::<serde_json::Value>()
            .await
            .unwrap();
        assert!(empty["isSuccess"].as_bool().unwrap());
        assert!(empty["data"].is_null());

        let image = b"\x89PNG\r\n\x1a\nbackground";
        let boundary = "reader-background-test-boundary";
        let mut multipart = format!(
            "--{boundary}\r\nContent-Disposition: form-data; name=\"file\"; filename=\"background.png\"\r\nContent-Type: image/png\r\n\r\n"
        )
        .into_bytes();
        multipart.extend_from_slice(image);
        multipart.extend_from_slice(format!("\r\n--{boundary}--\r\n").as_bytes());
        let uploaded = client
            .post(format!("{base_url}{READER_BACKGROUND_ROUTE}"))
            .header(
                reqwest::header::CONTENT_TYPE,
                format!("multipart/form-data; boundary={boundary}"),
            )
            .body(multipart)
            .send()
            .await
            .unwrap();
        assert_eq!(uploaded.status(), StatusCode::OK);
        let uploaded = uploaded.json::<serde_json::Value>().await.unwrap();
        assert_eq!(uploaded["data"]["contentType"], "image/png");
        assert_eq!(uploaded["data"]["fit"], "cover");

        let downloaded = client
            .get(format!("{base_url}{READER_BACKGROUND_IMAGE_ROUTE}"))
            .send()
            .await
            .unwrap();
        assert_eq!(downloaded.status(), StatusCode::OK);
        assert_eq!(
            downloaded.headers()[reqwest::header::CONTENT_TYPE],
            "image/png"
        );
        assert_eq!(downloaded.bytes().await.unwrap().as_ref(), image);

        let updated = client
            .post(format!("{base_url}{READER_BACKGROUND_SETTINGS_ROUTE}"))
            .json(&serde_json::json!({
                "enabled": false,
                "fit": "contain",
                "position": "bottom",
                "overlay": 0.7,
            }))
            .send()
            .await
            .unwrap()
            .json::<serde_json::Value>()
            .await
            .unwrap();
        assert_eq!(updated["data"]["enabled"], false);
        assert_eq!(updated["data"]["fit"], "contain");
        assert_eq!(updated["data"]["position"], "bottom");

        let deleted = client
            .delete(format!("{base_url}{READER_BACKGROUND_ROUTE}"))
            .send()
            .await
            .unwrap()
            .json::<serde_json::Value>()
            .await
            .unwrap();
        assert_eq!(deleted["data"]["deleted"], true);

        server.abort();
        let _ = tokio::fs::remove_dir_all(dir).await;
    }
}
