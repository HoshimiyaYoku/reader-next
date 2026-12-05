use super::book::{load_chapter_content, load_chapters, BookContentRequest, ChapterListRequest};
use crate::api::AppState;
use crate::error::error::AppError;
use crate::model::{book::Book, book_chapter::BookChapter};
use crate::service::book_service::ReadingProgressUpdate;
use crate::util::{crypto::random_string, time::now_ts};
use axum::{
    extract::{DefaultBodyLimit, FromRequestParts, Path, Query, State},
    http::{header, request::Parts, HeaderMap, HeaderValue, StatusCode},
    middleware,
    response::{Html, IntoResponse, Redirect, Response},
    routing::{get, post},
    Form, Router,
};
use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine};
use hmac::{Hmac, Mac};
use serde::Deserialize;
use sha2::{Digest, Sha256};
use std::{cmp::Reverse, fmt::Write, sync::OnceLock};

mod pagination;
use pagination::{chapter_page, ChapterPage, FontSize};

const SESSION_COOKIE: &str = "reader_kindle";
const REMEMBER_LOGIN_MAX_AGE: i64 = 30 * 24 * 60 * 60;
const FONT_COOKIE: &str = "reader_kindle_font";
const PAGE_LAYOUT_COOKIE: &str = "reader_kindle_page_layout";
const PREFERENCE_MAX_AGE: i64 = 365 * 24 * 60 * 60;
const TOC_PAGE_SIZE: usize = 40;

pub(crate) fn routes() -> Router<AppState> {
    Router::new()
        .route("/kindle", get(bookshelf))
        .route("/kindle/", get(|| async { Redirect::to("/kindle") }))
        .route("/kindle/login", get(show_login).post(login))
        .route("/kindle/logout", post(logout))
        .route("/kindle/books/:id", get(read).post(turn_chapter))
        .route("/kindle/books/:id/font", post(set_reading_settings))
        .route("/kindle/books/:id/settings", post(set_reading_settings))
        .route("/kindle/books/:id/toc", get(toc))
        .layer(DefaultBodyLimit::max(8 * 1024))
        .layer(middleware::map_response(private_response))
}

struct Session {
    user_ns: String,
    access_token: String,
    cookie: String,
}

#[axum::async_trait]
impl FromRequestParts<AppState> for Session {
    type Rejection = KindleError;

    async fn from_request_parts(parts: &mut Parts, state: &AppState) -> Result<Self, KindleError> {
        session(state, &parts.headers)
            .await?
            .ok_or(KindleError::LoginRequired)
    }
}

async fn session(state: &AppState, headers: &HeaderMap) -> Result<Option<Session>, AppError> {
    let Some(cookie) = read_cookie(headers, SESSION_COOKIE) else {
        return Ok(None);
    };
    let Some(token) = cookie
        .strip_prefix("s.")
        .and_then(|value| URL_SAFE_NO_PAD.decode(value).ok())
        .and_then(|bytes| String::from_utf8(bytes).ok())
        .filter(|token| token.contains(':'))
    else {
        return Ok(None);
    };
    Ok(state
        .user_service
        .check_auth(&token)
        .await?
        .map(|user| Session {
            user_ns: user.username,
            access_token: token,
            cookie: cookie.to_owned(),
        }))
}

#[derive(Deserialize)]
struct LoginForm {
    username: String,
    password: String,
    csrf: String,
    remember: Option<String>,
}

#[derive(Deserialize)]
struct CsrfForm {
    csrf: String,
}

#[derive(Deserialize)]
struct ChapterForm {
    csrf: String,
    revision: i64,
    index: i32,
}

#[derive(Deserialize)]
struct ReadQuery {
    chapter: Option<usize>,
    at: Option<usize>,
}

#[derive(Deserialize)]
struct ReadingSettingsForm {
    csrf: String,
    size: Option<FontSize>,
    layout: Option<PageLayout>,
    chapter: usize,
    at: usize,
}

#[derive(Clone, Copy, Default, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
enum PageLayout {
    #[default]
    Split,
    Left,
    Right,
}

impl PageLayout {
    const CHOICES: [(Self, &'static str); 3] = [
        (Self::Split, "左右分开"),
        (Self::Left, "左手模式"),
        (Self::Right, "右手模式"),
    ];

    fn value(self) -> &'static str {
        match self {
            Self::Split => "split",
            Self::Left => "left",
            Self::Right => "right",
        }
    }

    fn from_cookie(cookie: Option<&str>) -> Self {
        match cookie {
            Some("left") => Self::Left,
            Some("right") => Self::Right,
            _ => Self::Split,
        }
    }
}

#[derive(Deserialize)]
struct TocQuery {
    page: Option<usize>,
}

async fn show_login(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Response, KindleError> {
    if session(&state, &headers).await?.is_some() {
        return Ok(Redirect::to("/kindle").into_response());
    }
    let cookie = format!("l.{}", random_string(32));
    let mut response = login_form(&cookie, false, false);
    set_cookie(&mut response, &headers, SESSION_COOKIE, &cookie, None);
    Ok(response)
}

async fn login(
    State(state): State<AppState>,
    headers: HeaderMap,
    Form(form): Form<LoginForm>,
) -> Result<Response, KindleError> {
    let cookie = read_cookie(&headers, SESSION_COOKIE)
        .filter(|cookie| cookie.starts_with("l."))
        .ok_or(KindleError::Csrf)?;
    verify_csrf(cookie, &form.csrf)?;
    let remember = form.remember.as_deref() == Some("1");
    let data = match state
        .user_service
        .login(&form.username, &form.password, true, None)
        .await
    {
        Ok(data) => data,
        Err(AppError::BadRequest(_)) => return Ok(login_form(cookie, true, remember)),
        Err(err) => return Err(err.into()),
    };
    let token = data["accessToken"]
        .as_str()
        .ok_or_else(|| AppError::Internal(anyhow::anyhow!("login returned no access token")))?;
    let mut response = Redirect::to("/kindle").into_response();
    set_cookie(
        &mut response,
        &headers,
        SESSION_COOKIE,
        &format!("s.{}", URL_SAFE_NO_PAD.encode(token)),
        remember.then_some(REMEMBER_LOGIN_MAX_AGE),
    );
    Ok(response)
}

async fn logout(
    State(state): State<AppState>,
    headers: HeaderMap,
    session: Session,
    Form(form): Form<CsrfForm>,
) -> Result<Response, KindleError> {
    verify_csrf(&session.cookie, &form.csrf)?;
    state.user_service.logout(&session.access_token).await?;
    let mut response = Redirect::to("/kindle/login").into_response();
    set_cookie(&mut response, &headers, SESSION_COOKIE, "", Some(0));
    Ok(response)
}

async fn bookshelf(
    State(state): State<AppState>,
    session: Session,
) -> Result<Html<String>, KindleError> {
    let mut books = state.book_service.get_bookshelf(&session.user_ns).await?;
    books.sort_by_key(|book| Reverse(book.dur_chapter_time.unwrap_or(0)));
    let mut body = format!(
        "<h1>书架</h1><form method=\"post\" action=\"/kindle/logout\">{}<button type=\"submit\">退出登录</button></form>",
        hidden_fields(&session.cookie, None),
    );
    if books.is_empty() {
        body.push_str("<p>书架为空。请在 Reader Next 网页添加书籍。</p>");
    }
    for book in &books {
        let path = book_path(&book_id(book));
        let name = escape_html(&book.name);
        let author = escape_html(&book.author);
        let chapter = escape_html(book.dur_chapter_title.as_deref().unwrap_or_default());
        let _ = write!(
            body,
            "<div class=\"entry\"><h2>{name}</h2><div>{author}</div><div>{chapter}</div>\
             <a class=\"button\" href=\"{path}\">继续阅读</a> <a class=\"button\" href=\"{path}/toc\">目录</a></div>",
        );
    }
    Ok(page("书架", &body))
}

async fn read(
    State(state): State<AppState>,
    session: Session,
    headers: HeaderMap,
    Path(id): Path<String>,
    Query(query): Query<ReadQuery>,
) -> Result<Response, KindleError> {
    let book = shelf_book(&state, &session, &id).await?;
    let chapters = chapters(&state, &session, &book).await?;
    let index = current_index(&book, &chapters);
    let path = book_path(&id);
    if query.chapter.is_some_and(|chapter| chapter != index) {
        return Ok(conflict(&path));
    }
    let chapter = &chapters[index];
    let next = chapters.get(index + 1);
    let content = load_chapter_content(
        &state,
        &session.user_ns,
        BookContentRequest {
            chapter_url: Some(chapter.url.clone()),
            book_source_url: Some(book.origin.clone()),
            book_source: None,
            book_url: Some(book.book_url.clone()),
            book: Some(book.clone()),
            chapter: Some(chapter.clone()),
            next_chapter_url: next.map(|chapter| chapter.url.clone()),
            index: None,
            refresh: None,
        },
    )
    .await?;

    let size = FontSize::from_cookie(read_cookie(&headers, FONT_COOKIE));
    let layout = PageLayout::from_cookie(read_cookie(&headers, PAGE_LAYOUT_COOKIE));
    let content_page = chapter_page(&content, query.at.unwrap_or(0), size);
    let previous_chapter = index.checked_sub(1);
    let next_chapter = next.map(|_| index + 1);
    let has_navigation =
        content_page.total > 1 || previous_chapter.is_some() || next_chapter.is_some();
    let class = if has_navigation {
        " class=\"paged-reader\""
    } else {
        ""
    };
    let mut body = format!(
        "<div{class}><div class=\"reader-top\"><a href=\"/kindle\">书架</a> <a href=\"{path}/toc\">目录</a> \
         <a href=\"#font\">字号 {} · 翻页布局</a></div><h1 class=\"chapter-title\">{}</h1>",
        size.pixels(),
        escape_html(&chapter.title),
    );
    let _ = write!(
        body,
        "<div class=\"chapter chapter-{}\" style=\"font-size:{}px\">{}</div>",
        size.value(),
        size.pixels(),
        escape_html(content_page.text),
    );
    if has_navigation {
        let fields = hidden_fields(&session.cookie, Some(revision(&book)));
        render_page_navigation(
            &mut body,
            &path,
            index,
            &content_page,
            layout,
            chapters.len(),
            &fields,
        );

        let skip_previous = previous_chapter.filter(|_| content_page.previous.is_some());
        let skip_next = next_chapter.filter(|_| content_page.next.is_some());
        if skip_previous.is_some() || skip_next.is_some() {
            let _ = write!(body, "<form method=\"post\" action=\"{path}\">{fields}");
            if let Some(previous) = skip_previous {
                chapter_button(&mut body, previous, "上一章");
            }
            if let Some(next) = skip_next {
                chapter_button(&mut body, next, "下一章");
            }
            body.push_str("</form>");
        }
    }
    let _ = write!(body, "<a class=\"button\" href=\"{path}/toc\">目录</a>");
    reading_settings(
        &mut body,
        &path,
        &session,
        size,
        layout,
        index,
        content_page.start,
    );
    body.push_str("</div>");
    Ok(page(&chapter.title, &body).into_response())
}

async fn set_reading_settings(
    State(state): State<AppState>,
    session: Session,
    headers: HeaderMap,
    Path(id): Path<String>,
    Form(form): Form<ReadingSettingsForm>,
) -> Result<Response, KindleError> {
    verify_csrf(&session.cookie, &form.csrf)?;
    let book = shelf_book(&state, &session, &id).await?;
    let path = book_path(&book_id(&book));
    let mut response =
        Redirect::to(&chapter_page_url(&path, form.chapter, form.at)).into_response();
    if let Some(size) = form.size {
        set_cookie(
            &mut response,
            &headers,
            FONT_COOKIE,
            size.value(),
            Some(PREFERENCE_MAX_AGE),
        );
    }
    if let Some(layout) = form.layout {
        set_cookie(
            &mut response,
            &headers,
            PAGE_LAYOUT_COOKIE,
            layout.value(),
            Some(PREFERENCE_MAX_AGE),
        );
    }
    Ok(response)
}

async fn toc(
    State(state): State<AppState>,
    session: Session,
    Path(id): Path<String>,
    Query(query): Query<TocQuery>,
) -> Result<Html<String>, KindleError> {
    let book = shelf_book(&state, &session, &id).await?;
    let chapters = chapters(&state, &session, &book).await?;
    let current = current_index(&book, &chapters);
    let total_pages = chapters.len().div_ceil(TOC_PAGE_SIZE);
    let number = query
        .page
        .unwrap_or(current / TOC_PAGE_SIZE + 1)
        .clamp(1, total_pages);
    let start = (number - 1) * TOC_PAGE_SIZE;
    let path = book_path(&id);
    let mut body = format!(
        "<p><a class=\"button\" href=\"/kindle\">书架</a> <a class=\"button\" href=\"{path}\">继续阅读</a></p>\
         <h1>目录</h1><p>{}</p><form method=\"post\" action=\"{path}\" class=\"toc\">{}",
        escape_html(&book.name),
        hidden_fields(&session.cookie, Some(revision(&book))),
    );
    for (offset, chapter) in chapters.iter().skip(start).take(TOC_PAGE_SIZE).enumerate() {
        let index = start + offset;
        let title = if index == current {
            format!("{}（当前）", chapter.title)
        } else {
            chapter.title.clone()
        };
        chapter_button(&mut body, index, &title);
    }
    let _ = write!(body, "</form><p>第 {number} / {total_pages} 页</p><p>");
    if number > 1 {
        let _ = write!(
            body,
            "<a class=\"button\" href=\"{path}/toc?page={}\">上一页目录</a> ",
            number - 1,
        );
    }
    if number < total_pages {
        let _ = write!(
            body,
            "<a class=\"button\" href=\"{path}/toc?page={}\">下一页目录</a>",
            number + 1,
        );
    }
    body.push_str("</p>");
    Ok(page("目录", &body))
}

async fn turn_chapter(
    State(state): State<AppState>,
    session: Session,
    Path(id): Path<String>,
    Form(form): Form<ChapterForm>,
) -> Result<Response, KindleError> {
    verify_csrf(&session.cookie, &form.csrf)?;
    let book = shelf_book(&state, &session, &id).await?;
    let path = book_path(&id);
    if form.revision != revision(&book) {
        return Ok(conflict(&path));
    }
    let chapters = chapters(&state, &session, &book).await?;
    let chapter = usize::try_from(form.index)
        .ok()
        .and_then(|index| chapters.get(index))
        .ok_or(KindleError::InvalidChapter)?;

    // Selecting the already saved chapter keeps the other device's scroll position.
    if book.dur_chapter_index == Some(form.index) {
        return Ok(Redirect::to(&path).into_response());
    }
    let result = state
        .book_service
        .save_reading_progress(
            &session.user_ns,
            &book.book_url,
            Some(form.revision),
            ReadingProgressUpdate {
                index: form.index,
                position: Some(0),
                updated_at: now_ts(),
                chapter_title: Some(chapter.title.clone()),
                total_chapter_num: i32::try_from(chapters.len()).ok(),
                latest_chapter_title: chapters.last().map(|chapter| chapter.title.clone()),
            },
        )
        .await?;
    if !result.accepted {
        return Ok(conflict(&path));
    }
    Ok(Redirect::to(&path).into_response())
}

async fn shelf_book(state: &AppState, session: &Session, id: &str) -> Result<Book, KindleError> {
    state
        .book_service
        .find_shelf_book(&session.user_ns, |book| book_id(book) == id)
        .await?
        .ok_or(KindleError::BookUnavailable)
}

async fn chapters(
    state: &AppState,
    session: &Session,
    book: &Book,
) -> Result<Vec<BookChapter>, KindleError> {
    let chapters = load_chapters(
        state,
        &session.user_ns,
        ChapterListRequest {
            toc_url: book.toc_url.clone().filter(|url| !url.trim().is_empty()),
            book_url: Some(book.book_url.clone()),
            book_source_url: Some(book.origin.clone()),
            book_source: None,
            book: Some(book.clone()),
            refresh: None,
        },
    )
    .await?;
    if chapters.is_empty() {
        return Err(KindleError::NoChapters);
    }
    Ok(chapters)
}

fn book_id(book: &Book) -> String {
    hex::encode(Sha256::digest(book.book_url.as_bytes()))
}

fn book_path(id: &str) -> String {
    format!("/kindle/books/{id}")
}

fn current_index(book: &Book, chapters: &[BookChapter]) -> usize {
    (book.dur_chapter_index.unwrap_or(0).max(0) as usize).min(chapters.len() - 1)
}

fn revision(book: &Book) -> i64 {
    book.progress_revision.unwrap_or(0).max(0)
}

fn read_cookie<'a>(headers: &'a HeaderMap, cookie_name: &str) -> Option<&'a str> {
    let mut values = headers
        .get_all(header::COOKIE)
        .iter()
        .filter_map(|header| header.to_str().ok())
        .flat_map(|header| header.split(';'))
        .filter_map(|pair| pair.trim().split_once('='))
        .filter_map(|(name, value)| (name == cookie_name).then_some(value));
    let value = values.next()?;
    if values.next().is_some() {
        return None;
    }
    Some(value)
}

fn set_cookie(
    response: &mut Response,
    request_headers: &HeaderMap,
    name: &str,
    value: &str,
    max_age: Option<i64>,
) {
    // The backend serves HTTP directly. TLS-terminating proxies supply the external scheme.
    let secure = request_headers
        .get("x-forwarded-proto")
        .is_some_and(|proto| proto == "https");
    let secure = if secure { "; Secure" } else { "" };
    let mut cookie = format!("{name}={value}; Path=/kindle; HttpOnly; SameSite=Lax{secure}");
    match max_age {
        Some(0) => cookie.push_str("; Max-Age=0; Expires=Thu, 01 Jan 1970 00:00:00 GMT"),
        Some(seconds) => {
            let expires = chrono::Utc::now() + chrono::Duration::seconds(seconds);
            let _ = write!(
                cookie,
                "; Max-Age={seconds}; Expires={}",
                expires.format("%a, %d %b %Y %H:%M:%S GMT"),
            );
        }
        None => (),
    }
    response
        .headers_mut()
        .append(header::SET_COOKIE, HeaderValue::from_str(&cookie).unwrap());
}

fn csrf_mac(cookie: &str) -> Hmac<Sha256> {
    static KEY: OnceLock<String> = OnceLock::new();
    let key = KEY.get_or_init(|| random_string(48));
    let mut mac = Hmac::<Sha256>::new_from_slice(key.as_bytes()).expect("valid HMAC key");
    mac.update(cookie.as_bytes());
    mac
}

fn verify_csrf(cookie: &str, token: &str) -> Result<(), KindleError> {
    let mut tag = [0; 32];
    hex::decode_to_slice(token, &mut tag).map_err(|_| KindleError::Csrf)?;
    csrf_mac(cookie)
        .verify_slice(&tag)
        .map_err(|_| KindleError::Csrf)
}

fn hidden_fields(cookie: &str, revision: Option<i64>) -> String {
    let token = hex::encode(csrf_mac(cookie).finalize().into_bytes());
    let mut fields = format!("<input type=\"hidden\" name=\"csrf\" value=\"{token}\">");
    if let Some(revision) = revision {
        let _ = write!(
            fields,
            "<input type=\"hidden\" name=\"revision\" value=\"{revision}\">"
        );
    }
    fields
}

fn login_form(cookie: &str, invalid: bool, remember: bool) -> Response {
    let (status, notice) = if invalid {
        (
            StatusCode::UNAUTHORIZED,
            "<p>用户名或密码错误，请重试。</p>",
        )
    } else {
        (StatusCode::OK, "")
    };
    let checked = if remember { " checked" } else { "" };
    let body = format!(
        "<h1>登录</h1>{notice}<form method=\"post\" action=\"/kindle/login\">{}\
         <p><label for=\"username\">用户名</label><br><input id=\"username\" name=\"username\" autocomplete=\"username\" required></p>\
         <p><label for=\"password\">密码</label><br><input id=\"password\" type=\"password\" name=\"password\" autocomplete=\"current-password\" required></p>\
         <p><label><input type=\"checkbox\" name=\"remember\" value=\"1\"{checked}> 记住登录</label></p>\
         <button type=\"submit\">登录</button></form>",
        hidden_fields(cookie, None),
    );
    (status, page("登录", &body)).into_response()
}

fn conflict(path: &str) -> Response {
    let body = format!(
        "<h1>阅读进度已更新</h1><p>其他页面已保存新的阅读进度。</p>\
         <p><a class=\"button\" href=\"{path}\">继续最新进度</a> <a class=\"button\" href=\"/kindle\">书架</a></p>",
    );
    (StatusCode::CONFLICT, page("阅读进度已更新", &body)).into_response()
}

fn chapter_button(body: &mut String, index: usize, label: &str) {
    let _ = write!(
        body,
        "<button type=\"submit\" name=\"index\" value=\"{index}\">{}</button> ",
        escape_html(label),
    );
}

fn chapter_page_url(path: &str, chapter: usize, at: usize) -> String {
    format!("{path}?chapter={chapter}&at={at}")
}

fn page_link(body: &mut String, path: &str, chapter: usize, at: usize, label: &str) {
    let url = escape_html(&chapter_page_url(path, chapter, at));
    let _ = write!(body, "<a class=\"button\" href=\"{url}\">{label}</a> ");
}

fn render_page_navigation(
    body: &mut String,
    path: &str,
    index: usize,
    page: &ChapterPage<'_>,
    layout: PageLayout,
    chapter_count: usize,
    fields: &str,
) {
    let _ = write!(
        body,
        "<form method=\"post\" action=\"{path}\" class=\"page-nav page-nav-{}\" aria-label=\"翻页\">{fields}\
         <div class=\"page-nav-inner\"><span class=\"page-edges\"><span class=\"page-prev\">",
        layout.value(),
    );
    if let Some(at) = page.previous {
        page_link(body, path, index, at, "上一页");
    } else if let Some(previous) = index.checked_sub(1) {
        chapter_button(body, previous, "上一章");
    }
    body.push_str("</span><span class=\"page-next\">");
    if let Some(at) = page.next {
        page_link(body, path, index, at, "下一页");
    } else if index + 1 < chapter_count {
        chapter_button(body, index + 1, "下一章");
    }
    body.push_str("</span></span>");
    if page.total > 1 {
        let _ = write!(
            body,
            "<span class=\"page-count\">第 {} / {} 页</span>",
            page.number, page.total
        );
    }
    body.push_str("</div></form>");
}

fn reading_settings(
    body: &mut String,
    path: &str,
    session: &Session,
    size: FontSize,
    layout: PageLayout,
    chapter: usize,
    at: usize,
) {
    let _ = write!(
        body,
        "<form id=\"font\" method=\"post\" action=\"{path}/settings\" class=\"reading-settings\">{}\
         <input type=\"hidden\" name=\"chapter\" value=\"{chapter}\">\
         <input type=\"hidden\" name=\"at\" value=\"{at}\"><div>字号 ",
        hidden_fields(&session.cookie, None),
    );
    for choice in FontSize::CHOICES {
        let pixels = choice.pixels();
        let disabled = if choice == size { " disabled" } else { "" };
        let _ = write!(
            body,
            "<button type=\"submit\" name=\"size\" value=\"{}\" aria-label=\"字号 {pixels}\"{disabled}>{pixels}</button> ",
            choice.value(),
        );
    }
    body.push_str("</div><div>翻页布局 ");
    for (choice, label) in PageLayout::CHOICES {
        let disabled = if choice == layout { " disabled" } else { "" };
        let _ = write!(
            body,
            "<button type=\"submit\" name=\"layout\" value=\"{}\"{disabled}>{label}</button> ",
            choice.value()
        );
    }
    body.push_str("</div></form>");
}

fn page(title: &str, body: &str) -> Html<String> {
    Html(format!(
        "<!doctype html><html lang=\"zh-CN\"><head><meta charset=\"utf-8\">\
         <meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">\
         <title>{} - Reader Next</title><style>{STYLE}</style></head>\
         <body><div id=\"page\">{body}</div></body></html>",
        escape_html(title),
    ))
}

const STYLE: &str = "
body { margin: 0; color: #000; background: #fff; font: 18px/1.6 sans-serif; word-wrap: break-word; }
#page { max-width: 38em; margin: 0 auto; padding: 12px; }
h1, h2 { line-height: 1.3; }
h1 { font-size: 1.4em; }
h2 { font-size: 1.15em; margin: 0 0 .3em; }
.entry { border-top: 1px solid #000; margin-top: .8em; padding-top: .8em; }
.reader-top { font-size: 16px; line-height: 1.3; }
.reader-top a { display: inline-block; color: #000; padding: 6px 5px; }
.chapter-title { font-size: 1.1em; margin: .3em 0 .4em; }
.chapter { white-space: pre-wrap; font-family: serif; line-height: 1.45; margin: 0 0 .5em; }
.reading-settings { margin-top: .65em; }
.reading-settings button[disabled] { background: #000; color: #fff; opacity: 1; }
.paged-reader { padding-bottom: 4.5em; }
.page-nav { position: fixed; z-index: 1; bottom: 0; left: 0; right: 0; margin: 0; background: #fff; border-top: 1px solid #000; }
.page-nav-inner { max-width: 38em; margin: 0 auto; padding: 2px 12px; text-align: center; overflow: hidden; }
.page-nav-split .page-prev, .page-nav-left .page-edges { float: left; }
.page-nav-split .page-next, .page-nav-right .page-edges { float: right; }
.page-nav-left .page-nav-inner { text-align: right; }
.page-nav-right .page-nav-inner { text-align: left; }
.page-nav .button, .page-nav button { margin-right: 3px; }
.page-count { display: inline-block; padding: 13px 2px; font-size: .85em; }
button, input, .button { font: inherit; color: #000; }
button, .button { display: inline-block; max-width: 100%; padding: 9px 12px; margin: 3px 0; border: 1px solid #000; background: #fff; }
.button { text-decoration: none; }
input { width: 100%; max-width: 18em; padding: 6px; border: 1px solid #000; }
input[type=checkbox] { width: auto; }
button, input, .button { box-sizing: border-box; }
.toc button { display: block; width: 100%; text-align: left; }
";

fn escape_html(text: &str) -> String {
    let mut escaped = String::with_capacity(text.len());
    for character in text.chars() {
        match character {
            '&' => escaped.push_str("&amp;"),
            '<' => escaped.push_str("&lt;"),
            '>' => escaped.push_str("&gt;"),
            '"' => escaped.push_str("&quot;"),
            '\'' => escaped.push_str("&#39;"),
            character => escaped.push(character),
        }
    }
    escaped
}

async fn private_response(mut response: Response) -> Response {
    let headers = response.headers_mut();
    headers.insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    headers.insert(
        header::REFERRER_POLICY,
        HeaderValue::from_static("no-referrer"),
    );
    headers.insert(header::X_FRAME_OPTIONS, HeaderValue::from_static("DENY"));
    headers.insert(
        header::CONTENT_SECURITY_POLICY,
        HeaderValue::from_static(
            "default-src 'none'; style-src 'unsafe-inline'; form-action 'self'; base-uri 'none'; frame-ancestors 'none'",
        ),
    );
    response
}

enum KindleError {
    LoginRequired,
    Csrf,
    BookUnavailable,
    NoChapters,
    InvalidChapter,
    App(AppError),
}

impl From<AppError> for KindleError {
    fn from(error: AppError) -> Self {
        Self::App(error)
    }
}

impl IntoResponse for KindleError {
    fn into_response(self) -> Response {
        let (status, message) = match self {
            Self::LoginRequired => return Redirect::to("/kindle/login").into_response(),
            Self::Csrf => (StatusCode::FORBIDDEN, "表单已失效，请重新打开页面。"),
            Self::BookUnavailable => (StatusCode::NOT_FOUND, "书架中找不到这本书。"),
            Self::NoChapters => (StatusCode::NOT_FOUND, "这本书暂无可读章节。"),
            Self::InvalidChapter => (StatusCode::BAD_REQUEST, "找不到所选章节，请重新打开目录。"),
            Self::App(error) => {
                tracing::warn!("Kindle request failed: {error}");
                match error {
                    AppError::NotFound(_) | AppError::BadRequest(_) | AppError::Http(_) => {
                        (StatusCode::BAD_GATEWAY, "暂时无法读取书籍，请稍后重试。")
                    }
                    _ => (
                        StatusCode::INTERNAL_SERVER_ERROR,
                        "服务暂时不可用，请稍后重试。",
                    ),
                }
            }
        };
        let body =
            format!("<h1>{message}</h1><p><a class=\"button\" href=\"/kindle\">返回书架</a></p>");
        (status, page(message, &body)).into_response()
    }
}
