// // // // // // // // fn main() {
// // // // // // // //     let x = 10;
// // // // // // // //     println!("{x}");

// // // // // // // //     let mut y = 20;
// // // // // // // //     println!("{y}");

// // // // // // // //     y = 30;
// // // // // // // //     println!("{y}");
// // // // // // // // }

// // // // // // // fn main() {
// // // // // // //     let result = {
// // // // // // //         let x = 10;
// // // // // // //         let y = 20;

// // // // // // //         x + y
// // // // // // //     };

// // // // // // //     println!("{result}");
// // // // // // // }

// // // // // // fn main() {
// // // // // //     let accuracy = 85;

// // // // // //     if accuracy >= 90 {
// // // // // //         println!("Excellent");
// // // // // //     } else if accuracy >= 75 {
// // // // // //         println!("Good");
// // // // // //     } else {
// // // // // //         println!("Needs improvement");
// // // // // //     }
// // // // // // }
// // // // // fn main() {
// // // // //     let status_code = 200;

// // // // //     match status_code {
// // // // //         200 => println!("Success"),
// // // // //         400 => println!("Bad request"),
// // // // //         404 => println!("Not found"),
// // // // //         500 => println!("Server error"),
// // // // //         _ => println!("Unknown status"),
// // // // //     }
// // // // // }

// // // // fn main() {
// // // //     let score = 87;

// // // //     let grade = match score {
// // // //         90..=100 => "A",
// // // //         75..=89 => "B",
// // // //         60..=74 => "C",
// // // //         0..=59 => "D",
// // // //         _ => "Invalid",
// // // //     };

// // // //     println!("{grade}");
// // // // }

// // // fn main() {
// // //     let mut i = 1;

// // //     loop {
// // //         println!("{i}");

// // //         i += 1;

// // //         if i > 8 {
// // //             break;
// // //         }
// // //     }
// // // }

// // fn main() {
// //     for i in 1..=5 {
// //         println!("{i}");
// //     }
// // }
// // for i in (1..=5).rev() {
// //     println!("{i}");
// // }

// use std::io;

// fn main() {
//     let mut input = String::new();

//     println!("Enter your name:");

//     io::stdin()
//         .read_line(&mut input)
//         .expect("Input failed");

//     println!("Hello, {}", input.trim());
// }

// use std::io;

// fn main() {
//     let mut input = String::new();

//     println!("Enter a number:");

//     io::stdin()
//         .read_line(&mut input)
//         .expect("Input failed");

//     let number: i32 = input
//         .trim()
//         .parse()
//         .expect("Invalid number");

//     println!("Result: {}", number * 2);
// }