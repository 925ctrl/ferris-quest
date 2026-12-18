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
        // Your code here
        todo!("a builder for {}", url.into())
    }
}

impl RequestBuilder {
    pub fn method(self, method: impl Into<String>) -> RequestBuilder {
        // Your code here
        todo!("set the method to {}", method.into())
    }

    pub fn header(self, name: impl Into<String>, value: impl Into<String>) -> RequestBuilder {
        // Your code here
        todo!("add the header {}: {}", name.into(), value.into())
    }

    pub fn timeout(self, secs: u32) -> RequestBuilder {
        // Your code here
        todo!("set the timeout to {secs}")
    }

    pub fn build(self) -> Result<Request, BuildError> {
        // Your code here
        todo!("validate {} {} {:?} {}", self.method, self.url, self.headers, self.timeout_secs)
    }
}
