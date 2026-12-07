use rand::Rng;
use std::f64::consts::PI;

const DIMENSOES: usize = 5;
const NUM_PARTICULAS: usize = 50;
const MAX_ITERACOES: usize = 500;

const MIN_LIMITE: f64 = -5.12;
const MAX_LIMITE: f64 = 5.12;

// Hiperparâmetros do PSO
const W: f64 = 0.72;  // Inércia: mantém parte da velocidade anterior
const C1: f64 = 1.49; // Coeficiente cognitivo: atração para o melhor pessoal (pbest)
const C2: f64 = 1.49; // Coeficiente social: atração para o melhor global (gbest)

struct Particula {
    posicao: Vec<f64>,
    velocidade: Vec<f64>,
    melhor_posicao: Vec<f64>,
    melhor_valor: f64,
}

impl Particula {
    fn nova<R: Rng>(rng: &mut R) -> Self {
        let posicao: Vec<f64> = (0..DIMENSOES)
            .map(|_| rng.gen_range(MIN_LIMITE..=MAX_LIMITE))
            .collect();

        let velocidade: Vec<f64> = (0..DIMENSOES)
            .map(|_| rng.gen_range(-1.0..=1.0))
            .collect();

        let valor_inicial = funcao_objetivo(&posicao);

        Self {
            melhor_posicao: posicao.clone(),
            melhor_valor: valor_inicial,
            posicao,
            velocidade,
        }
    }
}

/// Função de Rastrigin (minimização). Mínimo global = 0.0 em x = [0.0, ..., 0.0].
fn funcao_objetivo(x: &[f64]) -> f64 {
    let a = 10.0;
    let soma: f64 = x
        .iter()
        .map(|&xi| xi * xi - a * (2.0 * PI * xi).cos())
        .sum();
    a * (x.len() as f64) + soma
}

fn main() {
    let mut rng = rand::thread_rng();

    // 1. Inicialização do enxame
    let mut enxame: Vec<Particula> = (0..NUM_PARTICULAS)
        .map(|_| Particula::nova(&mut rng))
        .collect();

    // 2. Identificação do melhor global inicial (gbest)
    let mut gbest_posicao = enxame[0].melhor_posicao.clone();
    let mut gbest_valor = enxame[0].melhor_valor;

    for p in &enxame {
        if p.melhor_valor < gbest_valor {
            gbest_valor = p.melhor_valor;
            gbest_posicao = p.melhor_posicao.clone();
        }
    }

    // 3. Loop principal de otimização
    for iter in 0..=MAX_ITERACOES {
        for p in enxame.iter_mut() {
            for d in 0..DIMENSOES {
                let r1: f64 = rng.gen();
                let r2: f64 = rng.gen();

                // Equação de atualização da velocidade
                let inercia = W * p.velocidade[d];
                let cognitivo = C1 * r1 * (p.melhor_posicao[d] - p.posicao[d]);
                let social = C2 * r2 * (gbest_posicao[d] - p.posicao[d]);

                p.velocidade[d] = inercia + cognitivo + social;

                // Atualização da posição respeitando os limites do domínio
                p.posicao[d] = (p.posicao[d] + p.velocidade[d]).clamp(MIN_LIMITE, MAX_LIMITE);
            }

            // Avaliação da nova posição
            let valor_atual = funcao_objetivo(&p.posicao);

            // Atualiza melhor pessoal (pbest)
            if valor_atual < p.melhor_valor {
                p.melhor_valor = valor_atual;
                p.melhor_posicao = p.posicao.clone();

                // Atualiza melhor global (gbest)
                if valor_atual < gbest_valor {
                    gbest_valor = valor_atual;
                    gbest_posicao = p.posicao.clone();
                }
            }
        }

        if iter % 50 == 0 || iter == MAX_ITERACOES {
            println!("Iteração {:>3} | Melhor valor (gbest): {:.8}", iter, gbest_valor);
        }
    }

    println!("\nResultado final:");
    println!("Melhor valor encontrado: {:.10}", gbest_valor);
    println!("Melhor posição: {:.6?}", gbest_posicao);
}