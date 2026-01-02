use crate::Html;

pub trait IntoHtml: Sized {
    fn into_html(self) -> Html<Self>;
}

impl<T> IntoHtml for T
where
    T: askama::Template,
{
    fn into_html(self) -> Html<Self> {
        Html::new(self)
    }
}
