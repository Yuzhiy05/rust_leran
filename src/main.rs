#![allow(dead_code, unused_imports)]
mod syntax;
mod yuz;
mod tmp;

use tmp::cc::A;
use syntax::{base, containers, generics, io, lifetime, smartptr};

fn main() {
    // io::test();
    //yuz::asyncfac::async_test();
    //genericsdemo::test();
    //syntaxdemo::test();
    //syntax::smartpointerdemo::custom_smartpointer_test();

    //smartpointerdemo::circular_reference_test();
    //smartpointerdemo::weak_reference_test();
    //smartptr::refcell_test2();
    let a = A {
        a: 10,
        options: vec!["option1".into(), "option2".into()],
    };
    println!("a: {}, options: {:?}", a.a, a.options);
}

