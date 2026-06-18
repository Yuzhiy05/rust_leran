//说明示例
fn longest<'a, 'b>(x: &'a str, y: &'b str) -> &'b str
where
    'a: 'b,
{
    if x.len() > y.len() { x } else { y }
}

struct ImportantExcerpt<'a> {
    part: &'a str,
}

impl<'a> ImportantExcerpt<'a> {
    fn level(&self) -> i32 {
        3
    }
}
