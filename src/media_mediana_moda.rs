use std::collections::HashMap;

pub fn media(numeros: &Vec<i32>) -> f64 {
    let mut soma = 0;

    for i in numeros {
        soma += i;
    }

    soma as f64 / numeros.len() as f64
}

pub fn mediana(numeros: &Vec<i32>) -> f64 {
    let mut numeros_sorted = numeros.clone();
    numeros_sorted.sort();
    println!("O vetor está em ordem crescente {:?}", numeros_sorted);

    let numero_meio = numeros.len() / 2;
    if numeros_sorted.len() % 2 == 0 {
        return media(&vec![
            numeros_sorted[numero_meio],
            numeros_sorted[numero_meio - 1],
        ]);
    }

    numeros_sorted[numero_meio] as f64
}

pub fn moda(numeros: Vec<i32>) -> i32 {
    // moda é o valor que mais se repete em um vetor
    let mut map = HashMap::new();
    for i in numeros {
        let contar = map.entry(i).or_insert(0);
        *contar += 1;
    }

    let mut maior_valor = 0;
    let mut maior_key = 0;

    // println!("{:?}", map);

    for (key, value) in map {
        if value > maior_valor {
            maior_valor = value;
            maior_key = key;
        }
    }
    maior_key
}
