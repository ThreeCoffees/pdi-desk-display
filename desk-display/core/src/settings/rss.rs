use heapless::{String, Vec};

pub const MAX_URLS: usize = 10;
pub const MAX_URL_LEN: usize = 128;

#[derive(Clone)]
pub struct RssFeedList {
    urls: Vec<String<MAX_URL_LEN>, MAX_URLS>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, defmt::Format)]
pub enum RssFeedError {
    TooManyUrls,
    UrlTooLong,
}

impl RssFeedList {
    pub const fn new() -> Self {
        Self { urls: Vec::new() }
    }

    pub fn replace(&mut self, input: &str) -> Result<(), RssFeedError> {
        let mut new_list = Self::new();

        for line in input.lines() {
            let url = line.trim();

            if url.is_empty() {
                continue;
            }

            new_list.add(url)?;
        }

        *self = new_list;
        Ok(())
    }

    pub fn to_string(&self) -> String<{ MAX_URLS * (MAX_URL_LEN + 1) }> {
        let mut result = String::new();

        for (i, url) in self.urls.iter().enumerate() {
            if i > 0 {
                result.push('\n').unwrap();
            }

            result.push_str(url.as_str()).unwrap();
        }

        result
    }

    fn add(&mut self, url: &str) -> Result<(), RssFeedError> {
        let url = String::try_from(url).map_err(|_| RssFeedError::UrlTooLong)?;

        self.urls.push(url).map_err(|_| RssFeedError::TooManyUrls)
    }

    pub fn iter(&self) -> impl Iterator<Item = &str> {
        self.urls.iter().map(|url| url.as_str())
    }

    pub fn is_empty(&self) -> bool {
        self.urls.is_empty()
    }
}

impl Default for RssFeedList {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use heapless::String;

    use super::{MAX_URL_LEN, MAX_URLS, RssFeedError, RssFeedList};

    #[test]
    fn replacement_trims_entries_and_ignores_blank_lines() {
        let mut feeds = RssFeedList::new();
        feeds
            .replace("  https://one.test/feed  \n\n  \thttps://two.test/feed\t\n")
            .unwrap();

        assert_eq!(
            feeds.to_string().as_str(),
            "https://one.test/feed\nhttps://two.test/feed"
        );
    }

    #[test]
    fn empty_replacement_clears_the_list() {
        let mut feeds = RssFeedList::new();
        feeds.replace("https://one.test/feed").unwrap();

        feeds.replace(" \n\t\n").unwrap();

        assert!(feeds.is_empty());
    }

    #[test]
    fn accepts_exact_url_and_count_limits() {
        let mut url = String::<MAX_URL_LEN>::new();
        for _ in 0..MAX_URL_LEN {
            url.push('x').unwrap();
        }

        let mut input = String::<{ MAX_URLS * (MAX_URL_LEN + 1) }>::new();
        for index in 0..MAX_URLS {
            if index != 0 {
                input.push('\n').unwrap();
            }
            input.push_str(url.as_str()).unwrap();
        }

        let mut feeds = RssFeedList::new();
        feeds.replace(input.as_str()).unwrap();

        assert_eq!(feeds.iter().count(), MAX_URLS);
        assert!(feeds.iter().all(|feed| feed.len() == MAX_URL_LEN));
    }

    #[test]
    fn rejects_over_limits_without_replacing_existing_feeds() {
        let mut feeds = RssFeedList::new();
        feeds.replace("https://existing.test/feed").unwrap();

        let mut too_long = String::<{ MAX_URL_LEN + 1 }>::new();
        for _ in 0..MAX_URL_LEN + 1 {
            too_long.push('x').unwrap();
        }
        assert_eq!(
            feeds.replace(too_long.as_str()),
            Err(RssFeedError::UrlTooLong)
        );
        assert_eq!(feeds.to_string().as_str(), "https://existing.test/feed");

        let mut too_many = String::<{ (MAX_URLS + 1) * 2 }>::new();
        for index in 0..MAX_URLS + 1 {
            if index != 0 {
                too_many.push('\n').unwrap();
            }
            too_many.push('x').unwrap();
        }
        assert_eq!(
            feeds.replace(too_many.as_str()),
            Err(RssFeedError::TooManyUrls)
        );
        assert_eq!(feeds.to_string().as_str(), "https://existing.test/feed");
    }
}
