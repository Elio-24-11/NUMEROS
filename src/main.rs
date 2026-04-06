use std::io;
struct Numero {
    valor: u64,
}

impl Numero {
    fn new(valor: u64) -> Self {
        Self { valor }
    }

    
    fn cuadrado(&self) -> u64 {
        self.valor * self.valor
    }

    fn es_par(&self) -> bool {
        if self.valor % 2 == 0 {
        return true 
        } else {
        return false    
        }       
    }

        fn invertido(&self) -> u64 {
            let mut nume = self.valor;
            let mut suma = 0;

        while nume != 0 {
            let  s = nume % 10;

            suma = suma * 10 + s;
            nume /= 10 ;
        }
        suma
     }
      

   fn es_capicua(&self) -> bool {
    if  self.valor == self.invertido() {
        return true 
    } else {
        return false
    }
}

fn cantidad_digitos(&self) -> u32 {
    if self.valor == 0 { return 1 };
    let  mut num = self.valor;
    let mut suma = 0;

while num != 0 {
      num /= 10 ;
    suma += 1;
  
}
suma
}

 fn elevado(&self, base: u64, exp: u32) -> u64 {
    base.pow(exp)
}

fn fibonacci(&self, n: u32) -> u64 {
        if n == 0 { return 0; }
        if n == 1 { return 1; }

        let mut a = 0;
        let mut b = 1;

        for _ in 2..=n {
            let suma = a + b;
            a = b;
            b = suma;
        }
        b
    }

    fn es_armstrong(&self) -> bool {
        let exponente = self.cantidad_digitos();
        let mut numer = self.valor;
        let mut sumador = 0;

    while numer != 0 {
        let  mut digito = numer % 10;

        digito = self.elevado(digito, exponente as u32);
        sumador += digito;
        numer /= 10;
    }
   self.valor == sumador
    }

    fn es_primo(&self) -> bool {
    if self.valor < 2 {
        return false;
    }

    let limite = (self.valor as f64).sqrt() as u64;

    for i in 2..=limite {
        if self.valor % i == 0 {
            return false;
        }
    }

    true
}
   
   fn eliminar_posicion(&self) -> u64 {

        println!("Ingresa la posición a eliminar:");
        let mut entrada = String::new();
        io::stdin().read_line(&mut entrada).unwrap();
        let posicion: u32 = entrada.trim().parse().unwrap();

        let num = self.valor;
        let digitos= self.cantidad_digitos();

        let pos = posicion - 1;
        let pot_der = self.elevado(10, digitos - pos - 1);    
        let pot_izq = pot_der * 10;                          

        let izq = num / pot_izq;
        let der = num % pot_der;

        (izq * pot_der) + der
    }
}


fn main() {
    let n = Numero::new(2027);

    println!("el cuadrado es: {} ",n.cuadrado());
    println!("el numero es par?: {} ",n.es_par());
    println!("el numero invertido es: {}",n.invertido());
    println!("el numero es capicua?: {}",n.es_capicua());
    println!("el numero tiene {} digitos",n.cantidad_digitos());
    println!("la potencia es {}", n.elevado(4,2));
    println!("el resultado del fibonacci es: {}",n.fibonacci(10));
    println!("el numero es armstrong?: {}",n.es_armstrong());
    println!("el numero es primo?: {}",n.es_primo());
    println!("el nuevo numero sin el digito es {}",n.eliminar_posicion());

}