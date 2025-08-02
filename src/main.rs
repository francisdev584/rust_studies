mod media_mediana_moda;
fn main () {
    let numeros = vec![1,1,2,3,4,4,4,5,6,0];
    println!("{}", media_mediana_moda::media(&numeros))
}
