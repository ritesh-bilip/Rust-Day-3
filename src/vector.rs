fn main(){
  // let mut v:Vec<i32>=Vec::new();
  // let mut v1=Vec::<i32>::new();
  // v.push(1);
  // v.push(2);
  // v.push(3);
  // let mut  v3=vec![1,2,3,4];

  // println!("v={:?}", v3);
  let vrr:Vec<&str>=vec!["one","two","three","four"];// vrr is the owner of the vector and it is passed to the function write_vrr
  write_vrr(&vrr);
  println!("vrr={:?}", vrr);

}
fn write_vrr(vrr2:&Vec<&str>){
  // vrr2[0]="zero";
  println!("vrr1={:?}", vrr2);
}