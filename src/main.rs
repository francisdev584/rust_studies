mod departamento_pessoas;
// mod pig_latin;
// mod media_mediana_moda;



fn main() {
    departamento_pessoas::run();
    // ### PIG LATIN CONVERTER ###
    // let palavra = String::from("time");
    // println!("{} em pig-latin eh {}", palavra, pig_latin::convert_to_pig_latin(&palavra));

    // let palavra = String::from("amor");
    // println!("{} em pig-latin eh {}", palavra, pig_latin::convert_to_pig_latin(&palavra));

    // let palavra = String::from("apple");
    // println!("{} em pig-latin eh {}", palavra, pig_latin::convert_to_pig_latin(&palavra));

    // let palavra = String::from("twitter");
    // println!("{} em pig-latin eh {}", palavra, pig_latin::convert_to_pig_latin(&palavra));

    // ### MEDIA MEDIANA E MODA ###
    // let numeros = vec![0, 1, 2, 2, 3, 4];
    // println!("A moda é: {}", media_mediana_moda::moda(numeros));

    // let numeros_impar = vec![0,1,2,3,6];
    // let numeros_par = vec![0,1,2,6];
    // println!("media impar: {}", media_mediana_moda::media(&numeros_impar));
    // println!("mediana ímpar: {}", media_mediana_moda::mediana(&numeros_impar));
    // println!("media par: {}", media_mediana_moda::media(&numeros_par));
    // println!("mediana par: {}", media_mediana_moda::mediana(&numeros_par));
}
