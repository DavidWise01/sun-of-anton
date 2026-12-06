use sun_of_anton::{Anton,Hegomon,CAPACITY};
fn main(){let mut a=Anton::default();for _ in 0..CAPACITY{a.step().unwrap();}std::fs::write("native-snapshot.bin",a.snapshot()).unwrap();println!("{}",Hegomon::checkpoint(&a).unwrap().iter().map(|b|format!("{b:02x}")).collect::<Vec<_>>().join(""));}
