//! The Worker behind a shop. It only handles checkout; Cloudflare serves the pages by itself.

mod order;

use futures_util::StreamExt;
use serde::Deserialize;
use worker::{
    Context, Env, Error, Fetch, Headers, Method, Request, RequestInit, Response, Result, Url,
    console_error, event,
};

use crate::order::{Catalog, Order};

/// The version that the requests were written for.
const STRIPE_VERSION: &str = "2026-09-30.endive";

/// Far more than a full cart needs.
const MAX_FORM_BYTES: usize = 10_000;

#[event(fetch)]
async fn fetch(request: Request, env: Env, _context: Context) -> Result<Response> {
    let url = request.url()?;
    if url.path() != "/checkout" {
        return Response::error("Not found", 404);
    }
    // The cart explains what happened, based on the part after the #.
    let target = if request.method() == Method::Post {
        match check_out(request, &env, &url).await {
            Ok(Some(payment_page)) => payment_page,
            Ok(None) => url.join("/cart#changed")?,
            Err(error) => {
                console_error!("Checkout failed: {error}");
                url.join("/cart#failed")?
            }
        }
    } else {
        url.join("/cart")?
    };
    Response::redirect_with_status(target, 303)
}

/// Returns the address of Stripe's payment page, or `None` if the cart doesn't fit the catalog.
async fn check_out(mut request: Request, env: &Env, url: &Url) -> Result<Option<Url>> {
    let Some(form) = read_form(&mut request).await? else {
        return Ok(None);
    };
    let website = env.assets("ASSETS")?;
    let mut catalog = website.fetch(url.join("/catalog.json")?, None).await?;
    let catalog: Catalog = catalog.json().await?;
    let Some(order) = Order::from_form(&form, &catalog) else {
        return Ok(None);
    };
    let body = order.to_stripe(&url.origin().ascii_serialization());
    create_session(env, body).await.map(Some)
}

/// Reads the form, or returns `None` if it's missing, too large or not text. Stops reading at the
/// limit, so a huge request can't fill the Worker's memory.
async fn read_form(request: &mut Request) -> Result<Option<String>> {
    let Ok(mut body) = request.stream() else {
        return Ok(None);
    };
    let mut form = Vec::new();
    while let Some(chunk) = body.next().await {
        form.extend(chunk?);
        if form.len() > MAX_FORM_BYTES {
            return Ok(None);
        }
    }
    Ok(String::from_utf8(form).ok())
}

async fn create_session(env: &Env, body: String) -> Result<Url> {
    #[derive(Deserialize)]
    struct Session {
        url: String,
    }
    #[derive(Deserialize)]
    struct Failure {
        error: StripeError,
    }
    #[derive(Deserialize)]
    struct StripeError {
        message: Option<String>,
    }

    let key = env
        .secret("STRIPE_SECRET_KEY")
        .map_err(|_| Error::from("the STRIPE_SECRET_KEY secret is missing"))?
        .to_string();
    // Only tests set this, to use a fake Stripe.
    let api = env.var("STRIPE_API").map_or_else(
        |_| "https://api.stripe.com".to_owned(),
        |url| url.to_string(),
    );

    let headers = Headers::new();
    headers.set("Authorization", &format!("Bearer {}", key.trim()))?;
    headers.set("Content-Type", "application/x-www-form-urlencoded")?;
    headers.set("Stripe-Version", STRIPE_VERSION)?;
    let mut init = RequestInit::new();
    init.with_method(Method::Post)
        .with_headers(headers)
        .with_body(Some(body.into()));
    let request = Request::new_with_init(&format!("{api}/v1/checkout/sessions"), &init)?;

    let mut response = Fetch::Request(request).send().await?;
    let status = response.status_code();
    let text = response.text().await?;
    if status != 200 {
        let message = serde_json::from_str::<Failure>(&text)
            .ok()
            .and_then(|failure| failure.error.message)
            .unwrap_or_default();
        return Err(Error::from(format!("Stripe answered {status}: {message}")));
    }
    Ok(serde_json::from_str::<Session>(&text)?.url.parse()?)
}
