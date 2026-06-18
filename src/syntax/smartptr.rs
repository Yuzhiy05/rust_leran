#![allow(dead_code)]

use std::{cell::RefCell, fmt::Display, ops::Deref, rc::Rc, rc::Weak};

pub fn box_test() {
    let x = 5;
    //类似std::unique_ptr 只能移动不能复制
    //在堆上创建
    let mut y = Box::new(x);
    *y += 1;
    println!("x: {}, y: {}", x, y);
}

pub fn rc_test() {
    let x = Rc::new(5);
    println!("Reference count: {}", Rc::strong_count(&x));
    let y = Rc::clone(&x);
    println!("x: {}, y: {}", x, y);
    println!("Reference count: {}", Rc::strong_count(&x));
}
struct Website {
    name: String,                // 固定信息，真正只读
    visitor_count: RefCell<u32>, // 可变计数器
}
impl Website {
    // 现在接收 &self 就能修改计数器！
    fn record_visit(&self) {
        let mut count = self.visitor_count.borrow_mut();
        *count += 1;
    }

    fn get_count(&self) -> u32 {
        *self.visitor_count.borrow()
    }
}
struct Website2 {
    name: String,            // 固定信息，真正只读
    visitor_count: Box<u32>, // 可变计数器
}
impl Website2 {
    // 只能接收 &mut self 来修改计数器 但是没必要这些修改都是内部修改的可追踪的
    fn record_visit(&mut self) {
        *(self.visitor_count) += 1;
    }

    fn get_count(&self) -> u32 {
        *(self.visitor_count)
    }
}
pub fn refcell_test() {
    let x = Website {
        name: "Example".into(),
        visitor_count: RefCell::new(0),
    };
    let x1 = &x;
    let x2 = &x;
    x1.record_visit();
    x2.record_visit();
    println!("Visitor count: {}", x.get_count());
}
pub fn refcell_test2() {
    let value = RefCell::new(5);

    // 获取不可变借用（运行时检查）
    let borrow1 = value.borrow(); // 多个只读借用是允许的
    let borrow2 = value.borrow();
    println!("{} and {}", borrow1, borrow2);

    // 获取可变借用（运行时检查）
    let mut borrow_mut = value.borrow_mut();
    *borrow_mut = 10;
    // 此时如果有未释放的不可变借用，会 panic!

    // 注意：borrow_mut 在作用域结束时自动释放
}
//循环引用列表示例
#[derive(Debug)]
enum List {
    Cons(i32, RefCell<Rc<List>>),
    Nil,
}

use List::{Cons, Nil};
impl List {
    fn tail(&self) -> Option<&RefCell<Rc<List>>> {
        match self {
            Cons(_, item) => Some(item),
            Nil => None,
        }
    }
}
pub fn circular_reference_test() {
    let a = Rc::new(Cons(5, RefCell::new(Rc::new(Nil))));

    println!("a initial rc count = {}", Rc::strong_count(&a));
    println!("a next item = {:?}", a.tail());

    let b = Rc::new(Cons(10, RefCell::new(Rc::clone(&a))));

    println!("a rc count after b creation = {}", Rc::strong_count(&a));
    println!("b initial rc count = {}", Rc::strong_count(&b));
    println!("b next item = {:?}", b.tail());

    if let Some(link) = a.tail() {
        *link.borrow_mut() = Rc::clone(&b);
    }

    println!("b rc count after changing a = {}", Rc::strong_count(&b));
    println!("a rc count after changing a = {}", Rc::strong_count(&a));

    //循环引用
    //println!("a next item = {:?}", a.tail());
}

//使用树结构引入weak
#[derive(Debug)]
struct Node {
    value: i32,
    parent: RefCell<Weak<Node>>,
    children: RefCell<Vec<Rc<Node>>>,
}

pub fn weak_reference_test() {
    let leaf = Rc::new(Node {
        value: 3,
        parent: RefCell::new(Weak::new()),
        children: RefCell::new(vec![]),
    });

    println!(
        "leaf strong = {}, weak = {}",
        Rc::strong_count(&leaf),
        Rc::weak_count(&leaf),
    );
    println!("leaf parent = {:?}", leaf.parent.borrow().upgrade());
    {
        let branch = Rc::new(Node {
            value: 5,
            parent: RefCell::new(Weak::new()),
            children: RefCell::new(vec![Rc::clone(&leaf)]),
        });

        *leaf.parent.borrow_mut() = Rc::downgrade(&branch);
    }
    //weak类型没有所有权,强引用没了自己也没了,所以需要升级为强引用upgrade,返回Option<Rc<Node>>
    //有值就是Some(Rc<Node>) 没有值就是None
    println!("leaf parent = {:?}", leaf.parent.borrow().upgrade());
    println!(
        "leaf strong = {}, weak = {}",
        Rc::strong_count(&leaf),
        Rc::weak_count(&leaf),
    );
}

//自定义类只能指针
//使用元组结构体
struct YBox<T>(T)
where
    T: Display;

impl<T: Display> YBox<T> {
    fn new(value: T) -> Self {
        YBox(value)
    }
    fn get(&self) -> &T {
        &self.0
    }
    fn set(&mut self, value: T) {
        self.0 = value;
    }
}

pub fn custom_smartpointer_test() {
    let ybox = YBox::new(10);
    //因为没实现Deref trait 不能直接解引用
    //println!("YBox contains: {}", *ybox);

    println!("YBox contains: {}", *ybox);
    //强制解引用 ybox.deref() 返回一个 &i32 通过*解引用得到i32
    force_deref_test(&ybox);

    //提前释放ybox
    drop(ybox);
    //
    println!("YBox has been dropped, but we can still use it here.");
}

fn force_deref_test(ptr: &i32) {
    println!("YBox contains: {}", *ptr);
}

impl<T: Display> Deref for YBox<T> {
    type Target = T;
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}
//简单的Drop trait实现
//Drop trait 包含在 prelude 中，所以无需导入它
impl<T: Display> Drop for YBox<T> {
    fn drop(&mut self) {
        println!("Dropping YBox with value: {}", self.0);
    }
}


fn rc_test2(){
    use std::rc::Rc;
use std::cell::RefCell;

    let data = Rc::new(RefCell::new(42));
    
    let ref1 = Rc::clone(&data);
    let ref2 = Rc::clone(&data);
    
    // ❌ 这里有问题！
    *ref1.borrow_mut() += 10;  // 获取第一个可变借用
    *ref2.borrow_mut() *= 2;   // 获取第二个可变借用 - 这会 panic！
    
    println!("最终值: {}", data.borrow());
}
