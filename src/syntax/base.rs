#![allow(dead_code)]
#![allow(unused)]

use std::{
    fmt::Display,
    ops::{AddAssign, Deref},
};

#[derive(Debug, Clone)]
pub struct Txt {
    name: String,
    age: u32,
}
impl Txt {
    pub fn new(str: &str, age: u32) -> Self {
        Txt {
            name: str.into(),
            age,
        }
    }

    pub fn combox(&self) -> String {
        format!("Name: {}, Age: {}", self.name, self.age)
    }
    pub fn age(&self) -> u32 {
        self.age
    }
}

impl Iterator for Txt {
    type Item = String;
    //实现迭代器trait的next方法
    fn next(&mut self) -> Option<Self::Item> {
        Some(self.combox())
    }
}

pub fn stuct_destruct_test() {
    let txt1 = Txt::new("Alice", 30);
    let Txt { name, age } = txt1;
    println!("Name: {}, Age: {}", name, age);
}

pub fn closure_test() {
    //创建闭包
    //省略大括号
    let add = |a: i32, b: i32| a + b;
    //||中间是参数列表，可以手动加返回类型
    let add2 = |a: i32, b: i32| -> i32 {
        println!("Adding {} and {}", a, b);
        a + b
    };
    let result = add(5, 3);
    println!("Result of closure: {}", result);
    //捕获外部变量 直接使用
    let is_equal = |a: i32| a == result;
    println!("Is equal: {}", is_equal(8));
}

pub fn cousume_iter_test() {
    let v1: Vec<i32> = vec![1, 2, 3];
    let v3 = v1.clone();

    let mut v3_iter = v3.iter();
    assert_eq!(v3_iter.next(), Some(&1));

    let v2: Vec<_> = v1.iter().map(|x| x + 1).collect();

    assert_eq!(v2, vec![2, 3, 4]);
}

#[derive(Copy, Clone)]
struct Adder {
    value: i32,
}
impl Adder {
    fn new(value: i32) -> Self {
        Adder { value }
    }
}

impl Deref for Adder {
    type Target = i32;
    fn deref(&self) -> &Self::Target {
        &self.value
    }
}

impl AddAssign<i32> for Adder {
    fn add_assign(&mut self, other: i32) {
        self.value += other;
    }
}
impl AddAssign for Adder {
    fn add_assign(&mut self, other: Self) {
        self.value += other.value;
    }
}
impl Display for Adder {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.value)
    }
}

pub fn deref_addassign_test() {
    let mut v_adder = vec![Adder::new(1), Adder::new(2), Adder::new(3)];

    for &mut mut item in &mut v_adder {
        item += 10;
        println!("Adder value: {}", item);
    }
    //这样写不行
    // for &mut item in &mut v_adder {
    //     item += 10;
    //     println!("Adder value: {}", item);
    // }
    for item in &mut v_adder {
        *item += 10;
        println!("Adder value: {}", item);
    }
}
