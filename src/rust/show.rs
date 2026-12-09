use simweb::{WebData, WebPage, html_encode};
use std::{collections::HashMap, error::Error, fs, path::PathBuf};
use markdown::to_html_with_options;

struct Md;
fn main() {
    Md {}.show()
}

impl WebPage for Md {
    fn main_load(&self) -> Result<String, Box<dyn Error>> {
        Ok(include_str! {"../html/show.html"}.to_string())
    }

    fn apply_specific(&self, page_map: &mut HashMap<&str, String>) -> Result<(), Box<dyn Error>> {
        let web = WebData::default();
        let src = web.param("src").unwrap_or_default();
        let path = PathBuf::from(&src);
        // TODO add a check that the path is within workspace
        let content = if let Some(ext) = path.extension()
            && ext.eq_ignore_ascii_case("md")
        {
            fs::read_to_string(&src).unwrap_or("# a problem in reading the markdown".to_string())
        } else {
            "# prohibited".to_string()
        };
        page_map.insert("path", html_encode(&src).to_string());
        
        page_map.insert("content", to_html_with_options(&content, &markdown::Options::gfm())?);
        
        Ok(())
    }
}
