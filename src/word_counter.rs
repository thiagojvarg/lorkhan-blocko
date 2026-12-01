pub fn count_words(text: &str) -> usize {
    text.split_whitespace().count()
}

#[cfg(test)]
mod tests {
    use super::count_words;

    #[test]
    fn texto_vacio_tiene_cero_palabras() {
        assert_eq!(count_words(""), 0);
    }

    #[test]
    fn solo_espacios_en_blanco() {
        assert_eq!(count_words(" \t\n  \r\n"), 0);
    }

    #[test]
    fn palabras_separadas_por_espacios() {
        assert_eq!(count_words("Hola mundo cruel"), 3);
    }

    #[test]
    fn palabras_separadas_por_saltos_de_linea() {
        assert_eq!(count_words("uno\ndos\n\ttres"), 3);
    }

    #[test]
    fn texto_en_espanol_con_tildes_y_enie() {
        assert_eq!(count_words("El niño comió una manzana"), 5);
    }

    #[test]
    fn puntuacion_pegada_a_las_palabras() {
        assert_eq!(count_words("Hola, mundo! ¿Cómo estás?"), 4);
        assert_eq!(count_words("Hola, mundo!"), 2);
    }

    #[test]
    fn espacios_multiples_entre_palabras() {
        assert_eq!(count_words("uno   dos\t\t\ntres"), 3);
    }
}
