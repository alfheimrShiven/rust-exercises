//! A string splitting iterator.
#![warn(missing_debug_implementations, rust_2018_idioms)]

/// An iterator that splits a string by a delimiter.
#[derive(Debug)]
pub struct StrSplit<'haystack, D> {
    remainder: Option<&'haystack str>,
    delimeter: D,
}

impl<'haystack, D> StrSplit<'haystack, D> {
    /// Creates a new `StrSplit` iterator.
    pub fn new(haystack: &'haystack str, delimeter:D) -> Self {
        Self {
            remainder: Some(haystack),
            delimeter,
        }
    }
}

pub trait Delimeter {
    fn find_bounds(&self, s: &str) -> Option<(usize, usize)>;
}

impl Delimeter for &str {
    fn find_bounds(&self, s: &str) -> Option<(usize, usize)> {
        s.find(self).map(|start| (start, start + self.len()))
    }
}

impl Delimeter for char {
    fn find_bounds(&self, s: &str) -> Option<(usize, usize)> {
        s.find(*self).map( |start| (start, start + self.len_utf8()) )
    }
}

impl<'haystack, D> Iterator for StrSplit<'haystack, D> 
where D: Delimeter
{
    type Item = &'haystack str; // associated type to StrSplit
    
    fn next(&mut self) -> Option<Self::Item> {
       if let Some(ref mut remainder) = self.remainder {
            if let Some((first_bound, end_bound)) = self.delimeter.find_bounds(remainder) {
                
                let until_delim: &'haystack str = &remainder[..first_bound];
                
                *remainder = &remainder[end_bound..]; // assign remainder (deref using *remainder) to the rest of the string after the delimiter
                
                Some(until_delim)
            } else {
                self.remainder.take()
            }
        } else {
        None
       }
    }
}

fn until_char<'haystack>(s: &'haystack str, c: char) -> &'haystack str { 
    // let delim: String = c.to_string();
    StrSplit::new(s, c).next().expect("StrSplit::new should always return at least one element")
}

#[test]
fn test_until_char() {
    assert_eq!(until_char("hello world", 'o'), "hell");
}

#[test]
fn it_works() {
    let haystack = "a b c d e";
    let letters: Vec<&str> = StrSplit::new(haystack, " ").collect();
    assert_eq!(letters, vec!["a", "b", "c", "d", "e"]);  
}