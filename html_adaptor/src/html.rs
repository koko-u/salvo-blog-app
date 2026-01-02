#[derive(Debug, Clone)]
pub struct Html<T>(T);

impl<T> Html<T> {
    pub fn new(template: T) -> Self {
        Self(template)
    }

    pub fn into_inner(self) -> T {
        self.0
    }
}

impl<T> salvo::Scribe for Html<T>
where
    T: askama::Template,
{
    fn render(self, res: &mut salvo::Response) {
        match self.into_inner().render() {
            Ok(body) => {
                res.add_header("content-type", "text/html; charset=utf-8", true)
                    .ok();
                res.render(body);
            }
            Err(err) => {
                tracing::error!("{:#?}", err);
                res.status_code(salvo::http::StatusCode::INTERNAL_SERVER_ERROR)
                    .render(err.to_string());
            }
        }
    }
}
