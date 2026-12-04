//! Icebreaker AN.4 : le serveur de l'atelier des animations
//! (`docs/icebreaker/PLAN-ANIMATIONS.md`), lancé par `.\icebreaker.ps1
//! animations` depuis la racine du dépôt. Comme l'atelier du donjon : il sert
//! la page sur cette machine seulement. Toute la logique (requête, réponse) est
//! dans `icebreaker_animations::serveur`.
//!
//! `GET /` la page ; `GET /catalogue`, `/modele?…`, `/clip?…` en JSON.

use icebreaker_animations::{
    FamilleDeCorps, Humanoides,
    serveur::{PAGE, repondre},
};
use std::{
    io::{BufRead, BufReader, Write},
    net::{TcpListener, TcpStream},
    path::Path,
    time::Duration,
};

/// Le port par défaut (`--port <n>` pour un autre).
const PORT: u16 = 8101;
/// Temps laissé à un navigateur pour envoyer sa requête.
const DELAI_LECTURE: Duration = Duration::from_secs(10);

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let port: u16 = args
        .iter()
        .position(|a| a == "--port")
        .and_then(|i| args.get(i + 1)?.parse().ok())
        .unwrap_or(PORT);
    if !Path::new(PAGE).exists() {
        eprintln!("Atelier des animations : {PAGE} introuvable, lancer depuis la racine du dépôt.");
        std::process::exit(1);
    }
    let ecoute = match TcpListener::bind(("127.0.0.1", port)) {
        Ok(ecoute) => ecoute,
        Err(e) => {
            eprintln!(
                "Atelier des animations : le port {port} est pris ({e}). Un atelier tourne \
                 peut-être déjà."
            );
            std::process::exit(1);
        },
    };
    println!("Atelier des animations : http://localhost:{port} (Ctrl+C pour arrêter)");
    for flux in ecoute.incoming().flatten() {
        std::thread::spawn(move || {
            let _ = servir(flux);
        });
    }
}

fn servir(mut flux: TcpStream) -> std::io::Result<()> {
    flux.set_read_timeout(Some(DELAI_LECTURE))?;
    let mut lecture = BufReader::new(flux.try_clone()?);
    let mut premiere = String::new();
    lecture.read_line(&mut premiere)?;
    let mut mots = premiere.split_whitespace();
    let (methode, cible) = (mots.next().unwrap_or(""), mots.next().unwrap_or("/"));
    let humanoides = Humanoides;
    let familles: [(&str, &dyn FamilleDeCorps); 1] = [("humanoides", &humanoides)];
    let reponse = repondre(&familles, methode, cible);
    write!(
        flux,
        "HTTP/1.1 {}\r\nContent-Type: {}\r\nContent-Length: {}\r\nCache-Control: \
         no-store\r\nConnection: close\r\n\r\n",
        reponse.ligne_etat(),
        reponse.genre,
        reponse.corps.len()
    )?;
    flux.write_all(&reponse.corps)
}
