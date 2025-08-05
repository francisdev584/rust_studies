use std::{collections::HashMap, io};

pub fn run() {
    let mut departamento_pessoas = HashMap::new();

    loop {
        println!("Digite o comando do tipo: Adicione <Pessoa> para <Departamento> ");
        let mut comando = String::new();
        io::stdin().read_line(&mut comando).expect("Erro ao ler variável comando");

        let comando = comando.trim();
        let mut token_comando = comando.split_whitespace();

        let pessoa = match token_comando.nth(1) {
            Some(p) => String::from(p),
            None => {
                println!("O comando digitado é inválido. 23");
                continue;
            }
        };

        let departamento = match token_comando.nth(1) {
            Some(d)=> String::from(d),
            None => {
                println!("O comando digitado é inválido. 31");
                continue;
            }
        };

        let empregado = departamento_pessoas.entry(departamento).or_insert(vec![]);
        empregado.push(pessoa);

        println!("{:?}",departamento_pessoas);
    }
}