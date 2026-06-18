use std::sync::mpsc;
use std::sync::{Arc, Mutex};
use std::thread;

/// 演示 mpsc 多生产者单消费者通道的基本用法。
///
/// 创建一个通道，在子线程中发送多条消息，主线程接收并打印。
///
/// # 示例
///
/// ```
/// async_test();
/// ```
pub fn async_test() {
    let (tx, rx) = mpsc::channel();

    thread::spawn(move || {
        let vals = vec![
            String::from("hi"),
            String::from("from"),
            String::from("the"),
            String::from("thread"),
        ];
        for val in vals {
            println!("val: {}", val);
            tx.send(val).unwrap();
        }
    });

    for received in rx {
        println!("Got: {}", received);
    }
}

//Mutex示例
pub fn mutex_test() {
    let counter = Arc::new(Mutex::new(0));
    let mut handles = vec![];

    for _ in 0..10 {
        let counter = Arc::clone(&counter);
        let handle = thread::spawn(move || {
            let mut num = counter.lock().unwrap();
            *num += 1;
        });
        handles.push(handle);
    }

    for handle in handles {
        handle.join().unwrap();
    }

    println!("Result: {}", *counter.lock().unwrap());
}

pub fn mutex_test2() {
    let data = Arc::new(Mutex::new(0));

    let d1 = Arc::clone(&data);
    let t1 = thread::spawn(move || {
        let mut num = d1.lock().unwrap();
        *num = 42;
    });

    let d2 = Arc::clone(&data);
    let t2 = thread::spawn(move || {
        let num = d2.lock().unwrap();
        println!("{}", *num);
    });

    t1.join().unwrap();
    t2.join().unwrap();
}
