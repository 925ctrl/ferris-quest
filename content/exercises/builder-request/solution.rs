#[derive(Debug, PartialEq)]
pub struct Request {
    pub url: String,
    pub method: String,
    pub headers: Vec<(String, String)>,
    pub timeout_secs: u32,
}

#[derive(Debug, PartialEq)]
pub enum BuildError {
    BadUrl,
    ZeroTimeout,
}

pub struct RequestBuilder {
    url: String,
    method: String,
    headers: Vec<(String, String)>,
    timeout_secs: u32,
}

impl Request {
    pub fn builder(url: impl Into<String>) -> RequestBuilder {
        RequestBuilder { url: url.into(), method: "GET".to_string(), headers: Vec::new(), timeout_secs: 30 }
    }
}

impl RequestBuilder {
    pub fn method(mut self, method: impl Into<String>) -> RequestBuilder {
        self.method = method.into();
        self
    }

    pub fn header(mut self, name: impl Into<String>, value: impl Into<String>) -> RequestBuilder {
        self.headers.push((name.into(), value.into()));
        self
    }

    pub fn timeout(mut self, secs: u32) -> RequestBuilder {
        self.timeout_secs = secs;
        self
    }

    pub fn build(self) -> Result<Request, BuildError> {
        if !self.url.starts_with("http://") && !self.url.starts_with("https://") {
            return Err(BuildError::BadUrl);
        }
        if self.timeout_secs == 0 {
            return Err(BuildError::ZeroTimeout);
        }
        Ok(Request { url: self.url, method: self.method, headers: self.headers, timeout_secs: self.timeout_secs })
    }
}
