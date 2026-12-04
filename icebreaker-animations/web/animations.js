// Icebreaker AN.6 et AN.7 : la page de l'atelier des animations (docs/icebreaker/PLAN-ANIMATIONS.md).
// Le serveur calcule tout le clip d'avance avec le vrai système de combat du jeu ; ici on ne fait que lire :
// aucune durée, aucun réglage de jeu n'est recopié dans ce fichier.
// Une « vue » = une scène three.js, ses listes et sa barre de phases ; la case « Comparer » en ouvre une seconde
// (préfixe `b_`), qui partage la lecture (temps en secondes) et la caméra de la première.
import * as THREE from "three";
import { OrbitControls } from "three/addons/controls/OrbitControls.js";

// ---- Couleurs (celles du client pour les coups de notre jeu : voxygen/src/scene/icebreaker_coups.rs) ----
const COULEUR_GU = { Preparation: 0xffd91a, Frappe: 0xff1a1a, Recuperation: 0x3380ff, Garde: 0x1aff4d };
// Part de la couleur gardée pour une zone dessinée mais non testée par le jeu à cette image.
const FACTEUR_PALE = 0.3;
const COULEUR_VELOREN = { Melee: 0xff8c1a, Rayon: 0xd94bff, Projectile: 0x2fe0e0 };
const COULEUR_PHASE = {
  Buildup: 0xffd91a, Action: 0xff1a1a, Recover: 0x3380ff, Charge: 0xff9a3d, Movement: 0xa070ff,
};
const COULEUR_SANS_PHASE = 0x555c66;
/// Hauteur visée par la caméra (mètres) et recul initial.
const CIBLE = new THREE.Vector3(0, 1.3, 0);
const CAMERA_DEPART = new THREE.Vector3(3.8, 2.8, -6.4);
/// Nombre maximal de segments de hitbox dessinés par image.
const MAX_SEGMENTS = 4096;
/// Facteur de recul de la caméra à la première ouverture de la seconde vue.
const RECUL_COMPARAISON = 1.3;
/// Tolérance en images quand on passe du temps (secondes) à un numéro d'image.
const EPSILON_IMAGE = 1e-6;
/// Les choix d'une vue, dans l'ordre des listes (aussi les clés de l'URL, préfixées `b_` pour la seconde vue).
const CHOIX = ["famille", "peuple", "sexe", "jeu", "geste"];

const $ = (id) => document.getElementById(id);

// ---- État commun ----
let temps = 0; // temps commun, en secondes
let lecture = true;
const caches = new Map();
const cube = new THREE.BoxGeometry(1, 1, 1);
const matOs = new THREE.Matrix4();
let suiviCamera = false; // évite que la synchro des caméras se rappelle elle-même

async function json(chemin) {
  const r = await fetch(chemin);
  if (!r.ok) throw new Error(`${chemin} : ${r.status} ${await r.text()}`);
  return r.json();
}

function montrerEtat(texte, erreur = false) {
  $("etat").textContent = texte;
  $("etat").className = erreur ? "erreur" : "";
}

function remplir(select, valeurs, courante) {
  select.replaceChildren(...valeurs.map(([id, libelle]) => {
    const o = document.createElement("option");
    o.value = id;
    o.textContent = libelle ?? id;
    return o;
  }));
  if (valeurs.some(([id]) => id === courante)) select.value = courante;
}

function hex(c) {
  return `#${c.toString(16).padStart(6, "0")}`;
}

// ---- Une vue ----
/// Crée une vue : `p` est le préfixe des identifiants ("" ou "b_").
function creerVue(p) {
  const conteneur = $(`${p}vue`);
  const rendu = new THREE.WebGLRenderer({ antialias: true });
  rendu.setPixelRatio(Math.min(window.devicePixelRatio, 2));
  conteneur.appendChild(rendu.domElement);
  const scene = new THREE.Scene();
  scene.background = new THREE.Color(0x14171c);
  const camera = new THREE.PerspectiveCamera(40, 1, 0.05, 100);
  camera.position.copy(CAMERA_DEPART);
  const controles = new OrbitControls(camera, rendu.domElement);
  controles.target.copy(CIBLE);
  controles.update();
  scene.add(new THREE.HemisphereLight(0xffffff, 0x404858, 1.4));
  const soleil = new THREE.DirectionalLight(0xffffff, 1.6);
  soleil.position.set(3, 6, -2);
  scene.add(soleil);
  scene.add(new THREE.GridHelper(8, 16, 0x3a414d, 0x262b33));

  // Le repère du jeu a Z en haut et le regard en +y : un groupe racine le tourne une fois vers Y en haut.
  const racine = new THREE.Group();
  racine.rotation.x = -Math.PI / 2;
  scene.add(racine);

  // Les hitboxes : un seul LineSegments, rempli à chaque image (dans le repère du jeu).
  const posHit = new Float32Array(MAX_SEGMENTS * 6);
  const colHit = new Float32Array(MAX_SEGMENTS * 6);
  const geoHit = new THREE.BufferGeometry();
  geoHit.setAttribute("position", new THREE.BufferAttribute(posHit, 3).setUsage(THREE.DynamicDrawUsage));
  geoHit.setAttribute("color", new THREE.BufferAttribute(colHit, 3).setUsage(THREE.DynamicDrawUsage));
  const lignesHit = new THREE.LineSegments(
    geoHit,
    new THREE.LineBasicMaterial({ vertexColors: true, depthTest: false, transparent: true }),
  );
  lignesHit.frustumCulled = false;
  lignesHit.renderOrder = 10;
  racine.add(lignesHit);

  const v = {
    p, conteneur, rendu, camera, controles, scene, racine, posHit, colHit, geoHit,
    catalogue: null, modele: null, clip: null, meshs: [], image: -1, generation: 0, actif: false,
    sel: Object.fromEntries(CHOIX.map((k) => [k, $(`${p}${k}`)])),
  };
  const ajuster = () => {
    const l = conteneur.clientWidth, h = conteneur.clientHeight;
    if (l === 0 || h === 0) return;
    rendu.setSize(l, h, false);
    camera.aspect = l / h;
    camera.updateProjectionMatrix();
  };
  new ResizeObserver(ajuster).observe(conteneur);
  ajuster();
  // Même caméra dans les deux vues : un mouvement de l'une est recopié dans l'autre.
  controles.addEventListener("change", () => {
    if (suiviCamera) return;
    suiviCamera = true;
    for (const w of vues) {
      if (w === v) continue;
      w.camera.position.copy(camera.position);
      w.controles.target.copy(controles.target);
      w.controles.update();
    }
    suiviCamera = false;
  });
  return v;
}

const vues = [];

function vuesActives() {
  return vues.filter((v) => v.actif);
}

/// Les gestes d'un jeu d'armes : les siens, puis les ultimes des classes qui le jouent.
function gestesDe(v, jeu) {
  const j = v.catalogue.jeux.find((x) => x.id === jeu);
  const propres = j ? j.gestes : [];
  const ultimes = v.catalogue.classes.flatMap((c) => c.ultimes).filter((g) => g.jeu === jeu);
  return [...propres, ...ultimes];
}

function remplirGestes(v, courant) {
  remplir(v.sel.geste, gestesDe(v, v.sel.jeu.value).map((g) => [g.id, g.libelle]), courant);
}

async function remplirListes(v, choix) {
  const famille = choix.famille;
  v.catalogue = await json(famille ? `/catalogue?famille=${encodeURIComponent(famille)}` : "/catalogue");
  remplir(v.sel.famille, [[famille ?? "humanoides", famille ?? "humanoides"]], famille);
  remplir(v.sel.peuple, v.catalogue.peuples.map((x) => [x.id, x.id]), choix.peuple);
  remplir(v.sel.sexe, v.catalogue.sexes.map((x) => [x.id, x.id]), choix.sexe);
  remplir(v.sel.jeu, v.catalogue.jeux.map((x) => [x.id, x.nom ?? x.id]), choix.jeu);
  remplirGestes(v, choix.geste);
}

// ---- Modèle ----
function viderModele(v) {
  for (const m of v.meshs) {
    if (!m) continue;
    v.racine.remove(m);
    m.material.dispose();
    m.dispose();
  }
  v.meshs = [];
}

function construireModele(v, m) {
  viderModele(v);
  const couleur = new THREE.Color();
  const mat = new THREE.Matrix4();
  m.os.forEach((os) => {
    if (os.voxels.length === 0) {
      v.meshs.push(null);
      return;
    }
    const mesh = new THREE.InstancedMesh(cube, new THREE.MeshLambertMaterial(), os.voxels.length);
    os.voxels.forEach((vox, k) => {
      // Le voxel occupe [pos, pos + 1] ; le modèle est décalé de `decalage` par rapport à l'os.
      mat.makeTranslation(vox.pos[0] + os.decalage[0] + 0.5, vox.pos[1] + os.decalage[1] + 0.5, vox.pos[2] + os.decalage[2] + 0.5);
      mesh.setMatrixAt(k, mat);
      mesh.setColorAt(k, couleur.setRGB(vox.couleur[0] / 255, vox.couleur[1] / 255, vox.couleur[2] / 255, THREE.SRGBColorSpace));
    });
    mesh.matrixAutoUpdate = false;
    mesh.frustumCulled = false;
    v.racine.add(mesh);
    v.meshs.push(mesh);
  });
}

// ---- Image courante d'une vue ----
function genreDe(im) {
  const gu = im.zones.map((z) => z.genre.Gu).find(Boolean);
  return gu ? ["gu", gu] : ["phase", im.phase];
}

function couleurPhase(im) {
  const [type, valeur] = genreDe(im);
  const c = type === "gu" ? COULEUR_GU[valeur] : COULEUR_PHASE[valeur];
  return c ?? COULEUR_SANS_PHASE;
}

/// Numéro de l'image de la vue au temps commun `t` (secondes) : la plus courte reste sur sa dernière image.
function imageAu(v, t) {
  return Math.max(0, Math.min(v.clip.images.length - 1, Math.floor(t * v.clip.images_par_seconde + EPSILON_IMAGE)));
}

function poserImage(v, n) {
  if (!v.clip) return;
  v.image = n;
  const im = v.clip.images[n];
  v.meshs.forEach((mesh, i) => {
    if (!mesh) return;
    matOs.fromArray(im.os[i]);
    mesh.matrix.copy(matOs);
  });
  // Hitboxes : segments relatifs au centre de la zone, dans le repère du jeu.
  let nSeg = 0;
  let tronque = false;
  const c = new THREE.Color();
  if ($("hitboxes").checked) {
    for (const z of im.zones) {
      const genre = z.genre.Gu ? COULEUR_GU[z.genre.Gu] : COULEUR_VELOREN[z.genre];
      c.setHex(genre ?? 0xffffff);
      // Une zone que le jeu ne teste pas à cette image (mêlée déjà appliquée) : pâle.
      if (z.testee === false) c.multiplyScalar(FACTEUR_PALE);
      for (const [a, b] of z.segments) {
        if (nSeg >= MAX_SEGMENTS) {
          tronque = true;
          break;
        }
        for (let k = 0; k < 3; k++) {
          v.posHit[nSeg * 6 + k] = z.centre[k] + a[k];
          v.posHit[nSeg * 6 + 3 + k] = z.centre[k] + b[k];
        }
        v.colHit.set([c.r, c.g, c.b, c.r, c.g, c.b], nSeg * 6);
        nSeg++;
      }
    }
  }
  v.geoHit.setDrawRange(0, nSeg * 2);
  v.geoHit.attributes.position.needsUpdate = true;
  v.geoHit.attributes.color.needsUpdate = true;
  $(`${v.p}curseur`).style.left = `${(n / Math.max(v.clip.images.length - 1, 1)) * 100}%`;
  const total = v.clip.images.length;
  const [type, valeur] = genreDe(im);
  const phase = type === "gu" ? `${valeur} (jeu de coups)` : (valeur ?? "aucune");
  $(`${v.p}texte`).innerHTML =
    `<b>${im.etat}</b>${im.capacite ? ` · ${im.capacite}` : ""}<br>phase : ${phase}<br>` +
    `image ${n + 1} / ${total} · ${(n / v.clip.images_par_seconde).toFixed(2)} s sur ` +
    `${((total - 1) / v.clip.images_par_seconde).toFixed(2)} s` +
    (tronque ? `<br><span style="color:#ff6b5e">hitboxes tronquées (plus de ${MAX_SEGMENTS} segments)</span>` : "");
}

function construirePhases(v) {
  const barre = $(`${v.p}phases`);
  for (const d of [...barre.querySelectorAll(".seg")]) d.remove();
  const n = v.clip.images.length;
  let debut = 0;
  for (let i = 1; i <= n; i++) {
    if (i < n && couleurPhase(v.clip.images[i]) === couleurPhase(v.clip.images[debut])) continue;
    const d = document.createElement("div");
    d.className = "seg";
    d.style.flex = `${i - debut} 0 0`;
    d.style.background = hex(couleurPhase(v.clip.images[debut]));
    d.title = `images ${debut + 1} à ${i}`;
    barre.insertBefore(d, $(`${v.p}curseur`));
    debut = i;
  }
}

// ---- Temps commun ----
/// Durée de la boucle : le clip le plus long des vues actives.
function duree() {
  return Math.max(0, ...vuesActives().filter((v) => v.clip).map((v) => v.clip.images.length / v.clip.images_par_seconde));
}

/// Images par seconde du clip le plus long : l'unité du curseur et des flèches.
function cadence() {
  const l = vuesActives().filter((v) => v.clip).sort((a, b) =>
    b.clip.images.length / b.clip.images_par_seconde - a.clip.images.length / a.clip.images_par_seconde);
  return l.length ? l[0].clip.images_par_seconde : 60;
}

function majCurseur() {
  const cad = cadence();
  $("image").max = Math.max(0, Math.round(duree() * cad) - 1);
  $("image").value = Math.floor(temps * cad + EPSILON_IMAGE);
}

/// Pose chaque vue à son image du temps commun ; `force` redessine même sans changement d'image.
function appliquerTemps(force = false) {
  for (const v of vuesActives()) {
    if (!v.clip) continue;
    const n = imageAu(v, temps);
    if (force || n !== v.image) poserImage(v, n);
  }
  majCurseur();
}

function allerTemps(s) {
  const d = duree();
  temps = Math.max(0, Math.min(s, Math.max(0, d - 1 / cadence())));
  appliquerTemps(true);
}

function pause(oui) {
  lecture = !oui;
  $("lecture").textContent = lecture ? "Pause" : "Lecture";
}

function pas(d) {
  pause(true);
  const cad = cadence();
  allerTemps((Math.floor(temps * cad + EPSILON_IMAGE) + d) / cad);
}

// ---- URL ----
const CLES_URL = [...CHOIX, ...CHOIX.map((k) => `b_${k}`), "comparer", "image", "pause", "vitesse"];

function lireUrl() {
  const p = new URLSearchParams(location.search);
  return Object.fromEntries(CLES_URL.filter((k) => p.has(k)).map((k) => [k, p.get(k)]));
}

function ecrireUrl() {
  const p = new URLSearchParams();
  for (const v of vuesActives()) for (const k of CHOIX) p.set(`${v.p}${k}`, v.sel[k].value);
  if ($("comparer").checked) p.set("comparer", "1");
  history.replaceState(null, "", `?${p}`);
}

// ---- Chargement ----
function requeteModele(v) {
  const s = v.sel;
  return `famille=${encodeURIComponent(s.famille.value)}&peuple=${encodeURIComponent(s.peuple.value)}` +
    `&sexe=${encodeURIComponent(s.sexe.value)}&jeu=${encodeURIComponent(s.jeu.value)}`;
}

function majPret() {
  document.body.dataset.pret = vuesActives().every((v) => v.clip && !v.enCours) ? "1" : "0";
}

async function charger(v) {
  const ma = ++v.generation;
  v.enCours = true;
  majPret();
  ecrireUrl();
  montrerEtat("Chargement...");
  try {
    const cleModele = requeteModele(v);
    if (!caches.has(cleModele)) caches.set(cleModele, await json(`/modele?${cleModele}`));
    const cleClip = `${cleModele}&geste=${encodeURIComponent(v.sel.geste.value)}`;
    if (!caches.has(cleClip)) caches.set(cleClip, await json(`/clip?${cleClip}`));
    if (ma !== v.generation) return;
    if (v.modele !== caches.get(cleModele)) {
      v.modele = caches.get(cleModele);
      construireModele(v, v.modele);
    }
    v.clip = caches.get(cleClip);
    construirePhases(v);
    temps = 0;
    for (const w of vuesActives()) if (w.clip) w.image = -1;
    appliquerTemps(true);
    montrerEtat(vuesActives().filter((w) => w.clip)
      .map((w) => `${w.clip.images.length} images à ${w.clip.images_par_seconde} par seconde`).join(" · ") + ".");
    v.enCours = false;
    majPret();
  } catch (e) {
    v.enCours = false;
    montrerEtat(String(e.message ?? e), true);
    console.error(e);
  }
}

// ---- Seconde vue ----
async function ouvrirComparaison(oui, choix = null) {
  $("comparer").checked = oui;
  for (const id of ["b_vue", "b_reglages", "b_phases"]) $(id).classList.toggle("cache", !oui);
  if (!oui) {
    vues[1].actif = false;
    ecrireUrl();
    majCurseur();
    majPret();
    return;
  }
  if (!vues[1]) vues.push(creerVue("b_"));
  const b = vues[1];
  const a = vues[0];
  // Par défaut la seconde vue reprend les choix de la première : on change une seule chose pour comparer.
  const depart = { ...Object.fromEntries(CHOIX.map((k) => [k, a.sel[k].value])), ...(choix ?? {}) };
  b.actif = true;
  b.enCours = true;
  majPret();
  await remplirListes(b, depart);
  // Deux vues côte à côte sont plus étroites : un peu de recul pour garder le personnage entier.
  if (!b.dejaVu) {
    b.dejaVu = true;
    const d = a.camera.position.clone().sub(a.controles.target).multiplyScalar(RECUL_COMPARAISON);
    a.camera.position.copy(a.controles.target).add(d);
    a.controles.update();
  }
  // Même caméra que la première vue.
  b.camera.position.copy(a.camera.position);
  b.controles.target.copy(a.controles.target);
  b.controles.update();
  await charger(b);
}

// ---- Commandes ----
function brancher(v) {
  for (const id of ["famille", "peuple", "sexe"]) v.sel[id].onchange = () => charger(v);
  v.sel.jeu.onchange = () => {
    remplirGestes(v);
    charger(v);
  };
  v.sel.geste.onchange = () => charger(v);
}

$("lecture").onclick = () => pause(lecture);
$("precedente").onclick = () => pas(-1);
$("suivante").onclick = () => pas(1);
$("image").oninput = (e) => {
  pause(true);
  allerTemps(Number(e.target.value) / cadence());
};
$("hitboxes").onchange = () => appliquerTemps(true);
$("comparer").onchange = async (e) => {
  await ouvrirComparaison(e.target.checked);
  brancher(vues[1]);
};
window.addEventListener("keydown", (e) => {
  if (e.target instanceof HTMLSelectElement) return;
  if (e.key === "ArrowLeft") { e.preventDefault(); pas(-1); }
  else if (e.key === "ArrowRight") { e.preventDefault(); pas(1); }
  // L'espace sur un bouton ou une case garde son rôle de clic.
  else if (e.key === " " && !(e.target instanceof HTMLButtonElement) &&
    !(e.target instanceof HTMLInputElement && e.target.type === "checkbox")) {
    e.preventDefault();
    pause(lecture);
  }
});

// ---- Boucle ----
let derniere = performance.now();
function boucle(maintenant) {
  const dt = Math.min((maintenant - derniere) / 1000, 0.1);
  derniere = maintenant;
  const d = duree();
  if (lecture && d > 0 && document.body.dataset.pret === "1") {
    temps += dt * Number($("vitesse").value);
    if (temps >= d) temps -= d;
    appliquerTemps();
  }
  for (const v of vuesActives()) {
    v.controles.update();
    v.rendu.render(v.scene, v.camera);
  }
  requestAnimationFrame(boucle);
}

// ---- Pilotage sans les mains (captures) ----
/// Le pilotage d'une vue : la seconde se pilote par `atelier.b`.
function pilote(v) {
  return {
    get clip() { return v.clip; },
    get modele() { return v.modele; },
    /// Premier indice d'image dont la phase (ou le genre GU) est `nom` (`Action`, `Frappe`...).
    trouverPhase(nom) {
      return v.clip.images.findIndex((im) => genreDe(im)[1] === nom);
    },
    /// Change un ou plusieurs choix (`peuple`, `sexe`, `jeu`, `geste`) et recharge.
    async choisir(choix = {}) {
      for (const k of ["famille", "peuple", "sexe"]) if (choix[k] !== undefined) v.sel[k].value = choix[k];
      if (choix.jeu !== undefined) {
        v.sel.jeu.value = choix.jeu;
        remplirGestes(v, choix.geste);
      } else if (choix.geste !== undefined) v.sel.geste.value = choix.geste;
      await charger(v);
    },
  };
}

window.atelier = {
  get clip() { return vues[0]?.clip; },
  get modele() { return vues[0]?.modele; },
  trouverPhase: (nom) => pilote(vues[0]).trouverPhase(nom),
  choisir: (choix) => pilote(vues[0]).choisir(choix),
  pause,
  /// Va à l'image `n` de la vue la plus longue (le curseur) ; en vue simple, l'image `n` du clip.
  allerImage(n) {
    pause(true);
    allerTemps(n / cadence());
  },
  /// Va au temps commun `s` (secondes), pour poser deux vues au même instant.
  allerTemps(s) {
    pause(true);
    allerTemps(s);
  },
  /// Ouvre ou ferme la seconde vue, avec ses choix (peuple, sexe, jeu, geste).
  async comparer(oui = true, choix = null) {
    await ouvrirComparaison(oui, choix);
    if (oui) brancher(vues[1]);
  },
  get b() { return vues[1] ? pilote(vues[1]) : null; },
  /// Place la caméra (repère three.js : Y en haut) pour les captures ; l'autre vue suit.
  camera(x, y, z) {
    vues[0].camera.position.set(x, y, z);
    vues[0].controles.update();
  },
};

async function demarrer() {
  try {
    const url = lireUrl();
    const a = creerVue("");
    a.actif = true;
    vues.push(a);
    brancher(a);
    await remplirListes(a, url);
    if (url.vitesse) $("vitesse").value = url.vitesse;
    if (url.pause) pause(true);
    requestAnimationFrame(boucle);
    if (url.comparer) {
      const b = Object.fromEntries(CHOIX.filter((k) => url[`b_${k}`] !== undefined).map((k) => [k, url[`b_${k}`]]));
      await charger(a);
      await window.atelier.comparer(true, Object.keys(b).length ? b : null);
    } else {
      await charger(a);
    }
    if (url.image !== undefined) window.atelier.allerImage(Number(url.image));
  } catch (e) {
    montrerEtat(String(e.message ?? e), true);
    console.error(e);
  }
}
demarrer();
