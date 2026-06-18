#![warn(dead_code)]
#![allow(unused)]
//基本容器使用

pub fn vec_test() {
    //创建vector
    //显式声明类型使用new函数
    let mut vec1: Vec<i32> = Vec::new();

    vec1.push(1);
    vec1.push(2);
    //使用vec! 宏
    //[value:count]
    let mut vec2 = vec!['c'; 5];

    //宏的第二种写法
    //直接指定元素
    let _vec3 = vec![1, 3, 4, 5];

    //不指定元素类似于Vec::new
    let _vec4: Vec<i32> = vec![];

    //遍历vec
    for val in &vec1 {
        println!("vec的值为{}", val)
    }
    //遍历中修改
    //注意遍历中每项获取的是vec1元素的的可变引用除了函数调用,获取引用的值必须解引用 *
    for val in &mut vec2 {
        *val = char::from_u32((*val as u32) + 10).unwrap();
        println!("vec2的值为{}", val);
    }
}
