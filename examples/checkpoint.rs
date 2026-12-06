use sun_of_anton::{Anton,Hegomon,CAPACITY,Trajectory};
fn main(){
 let mut a=Anton::default();for _ in 0..CAPACITY{a.step().unwrap();}
 std::fs::write("native-snapshot.bin",a.snapshot()).unwrap();
 println!("{}",Hegomon::checkpoint(&a).unwrap().iter().map(|b|format!("{b:02x}")).collect::<Vec<_>>().join(""));
 let mut corpus=Vec::new();
 for h in -13i8..=13{for o in -13i8..=13{for n in -13i8..=13{
 let mut t=Trajectory::new([h,o,n]).unwrap();
 loop{let b=t.snapshot();corpus.push(b.len() as u8);corpus.extend(b);corpus.extend(t.commitment());if t.pulse().is_none(){break}}
 }}}
 std::fs::write("native-trajectories.bin",corpus).unwrap();
}
