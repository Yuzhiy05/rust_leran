//类型泛型
#![allow(dead_code)]
#![allow(unused)]

use std::fmt::{Debug, Display};
enum FileKind {
    Txt,
    Pdf,
    Json,
    Xml,
}

struct Yfile<T> {
    filekisds: FileKind,
    pub filetitle: String,
    filecontent: T,
}

impl<T> Yfile<T> {
    fn filecon(&self) -> &T {
        println!("泛型实现");
        &self.filecontent
    }
    fn new(kind: FileKind, filetitle: &str, filecont: T) -> Self {
        Yfile {
            filekisds: (kind),
            filetitle: (filetitle.into()),
            filecontent: (filecont),
        }
    }
}

// 没法特化实现 会导致原实现重定义
// impl Yfile<char> {
//     fn filecon(&self) -> i32 {
//         println!("使用特化");
//         self.filecontent as i32
//     }
// }
pub fn test() {
    let file = Yfile::new(FileKind::Txt, "普通文件", 10);
    println!("文件内容为{},", file.filecon());
    println!("{}---{}", file.yprint(), file.yprint2());

    yprint3(10.1);
}

//trait
//类似于c#的接口

//定义trait
//
trait Printable {
    fn yprint(&self) -> String;
    //默认实现
    fn yprint2(&self) -> String {
        format!("带有默认实现的trait")
    }
}
//为类型实现trait
impl<T: Display> Printable for Yfile<T> {
    fn yprint(&self) -> String {
        format!("自定义trait{}-{}", self.filetitle, self.filecontent)
    }
}

//使用trait做参数类型约束
//语法糖
fn yprint3(item: impl Display) {
    println!("可打印类型{}", item)
}
//可加引用修饰符
fn yprint3_1(item: &impl Display) {
    println!("可打印类型{}", item)
}

fn yprint4<T: Display>(item: T) {
    println!("可打印类型{}", item)
}

//指定符合多个约束
fn yprint5(item: impl Printable + Display) {
    println!("指定泛型参数符合多约束{}", item)
}
fn yprint6<T: Printable + Display>(item: T) {
    println!("指定泛型参数符合多约束{}", item)
}

//使用where简化泛型参数约束

fn yprint7<T, U>(item1: T, item2: U)
where
    T: Display + Debug,
    U: Display + Printable,
{
}

//泛型指定返回类型
fn yprint8(item1: impl Display + Debug) -> impl Display + Debug {
    item1
}

fn lagest<T: PartialOrd + Copy>(list: &[T]) -> T {
    let mut largest = list[0];
    for &item in list.iter() {
        if item > largest {
            largest = item;
        }
    }
    largest
}

//泛型参数约束为闭包或函数
fn apply<F>(f: F) -> i32
where
    F: Fn(i32) -> i32,
{
    f(5)
}


pub trait Draw {
    fn draw(&self);
}

pub struct Screen{
    pub components: Vec<Box<dyn Draw>>,
}

impl Screen {
    pub fn run(&self) {
        for component in self.components.iter() {
            component.draw();
        }
    }
}

