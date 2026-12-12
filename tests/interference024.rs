// INTERFERENCE-024R: oriented spectral simplex, no external dependencies.
pub const CHANNELS: [char;9]=['R','G','B','M','E','A','O','P','T'];
pub fn boundary(cell:u16)->Option<Vec<(u16,i32)>> {
    if cell==0 || cell>=512 {return None}
    if cell.count_ones()==1 {return Some(vec![])}
    let mut sign=1;
    let mut out=Vec::new();
    for i in 0..9 {let bit=1u16<<i;if cell&bit!=0 {out.push((cell^bit,sign));sign=-sign;}}
    Some(out)
}
#[test]
fn all_oriented_boundaries_square_to_zero(){
    for cell in 1..512u16 {
        let mut total=[0i32;512];
        for (face,s) in boundary(cell).unwrap(){
            for (sub,t) in boundary(face).unwrap(){total[sub as usize]+=s*t;}
        }
        assert!(total.iter().all(|&x|x==0));
    }
    assert!(boundary(0).is_none());
    assert!(boundary(512).is_none());
}
#[test]
fn spectral_inventory_and_binary_ranks(){
    let mut counts=[0usize;9];let mut ranks=[0usize;9];
    for cell in 1..512u16 {counts[cell.count_ones() as usize-1]+=1;}
    for d in 1..9 {
        let mut basis=[[0u64;8];512];
        for cell in (1..512u16).filter(|c|c.count_ones() as usize==d+1){
            let mut v=[0u64;8];
            for (f,_) in boundary(cell).unwrap(){v[f as usize/64]^=1u64<<(f%64);}
            for p in (0..512).rev(){
                if v[p/64]&(1u64<<(p%64))==0 {continue}
                if basis[p]==[0;8] {basis[p]=v;ranks[d]+=1;break}
                for j in 0..8 {v[j]^=basis[p][j];}
            }
        }
    }
    assert_eq!(counts,[9,36,84,126,126,84,36,9,1]);
    assert_eq!(ranks,[0,8,28,56,70,56,28,8,1]);
}
