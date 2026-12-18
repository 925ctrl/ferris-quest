#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults() {
        let req = Request::builder("https://rust-lang.org").build().unwrap();
        assert_eq!(req.url, "https://rust-lang.org");
        assert_eq!(req.method, "GET");
        assert!(req.headers.is_empty());
        assert_eq!(req.timeout_secs, 30);
    }

    #[test]
    fn chains_options() {
        let req = Request::builder("http://tower/api")
            .method("POST")
            .header("Accept", "text/plain")
            .header("X-Quest", "summit")
            .timeout(5)
            .build()
            .unwrap();
        assert_eq!(req.method, "POST");
        assert_eq!(
            req.headers,
            vec![("Accept".to_string(), "text/plain".to_string()), ("X-Quest".to_string(), "summit".to_string())]
        );
        assert_eq!(req.timeout_secs, 5);
    }

    #[test]
    fn accepts_str_and_string() {
        let url = String::from("https://a.dev");
        let req = Request::builder(url).method(String::from("PUT")).header(String::from("K"), "v").build().unwrap();
        assert_eq!(req.method, "PUT");
        assert_eq!(req.headers[0].0, "K");
    }

    #[test]
    fn rejects_bad_url() {
        assert_eq!(Request::builder("ftp://x").build(), Err(BuildError::BadUrl));
        assert_eq!(Request::builder("localhost").build(), Err(BuildError::BadUrl));
    }

    #[test]
    fn rejects_zero_timeout() {
        assert_eq!(Request::builder("https://a.dev").timeout(0).build(), Err(BuildError::ZeroTimeout));
    }
}
