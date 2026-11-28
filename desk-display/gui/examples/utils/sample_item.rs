use rss_parser::types::{PubDate, RssItem};

pub fn sample_item(
    title: &str,
    link: &str,
    description: &str,
    author: &str,
    date: (u16, u8, u8),
) -> RssItem {
    RssItem {
        title: title.try_into().unwrap(),
        link: link.try_into().unwrap(),
        description: description.try_into().unwrap(),
        author: author.try_into().unwrap(),
        pub_date: Some(PubDate::new(date.0, date.1, date.2).unwrap()),
    }
}
