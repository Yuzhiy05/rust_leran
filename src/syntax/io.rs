#[allow(unused)]
use std::{
    env,
    fs::File,
    io::{Read, Write},
};

pub fn test() {
    let file = File::options()
        .read(true)
        .write(true)
        .open("D:/workfile/rust/rust_learn/src/asset/test.txt");

    let mut file = match file {
        Ok(file) => file,
        Err(error) => panic!("文件打开失败{}", error),
    };

    file.write_all("1111".as_bytes()).expect("写入失败");

    let mut buffer = String::new();

    file.read_to_string(&mut buffer).expect("读取失败");
    println!("读取数据{}", buffer);
}

pub fn readcliargs() {
    let args: Vec<String> = env::args().collect();
    println!("命令行参数为{:?}", args);
}
