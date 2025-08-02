mod media_mediana_moda;
fn main() {
    let numeros = vec![0, 1, 2, 2, 3, 4];
    println!("A moda é: {}", media_mediana_moda::moda(numeros));

    // let numeros_impar = vec![0,1,2,3,6];
    // let numeros_par = vec![0,1,2,6];
    // println!("media impar: {}", media_mediana_moda::media(&numeros_impar));
    // println!("mediana ímpar: {}", media_mediana_moda::mediana(&numeros_impar));
    // println!("media par: {}", media_mediana_moda::media(&numeros_par));
    // println!("mediana par: {}", media_mediana_moda::mediana(&numeros_par));
}
