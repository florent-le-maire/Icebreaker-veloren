// Icebreaker AN.6 : la page de l'atelier des animations (docs/icebreaker/PLAN-ANIMATIONS.md).
// Le serveur calcule tout le clip d'avance avec le vrai système de combat du jeu ; ici on ne fait que lire :
// aucune durée, aucun réglage de jeu n'est recopié dans ce fichier.
import * as THREE from "three";
import { OrbitControls } from "three/addons/controls/OrbitControls.js";

// ---- Couleurs (celles du client pour les coups de notre jeu : voxygen/src/scene/icebreaker_coups.rs) ----
const COULEUR_GU = { Preparation: 0xffd91a, Frappe: 0xff1a1a, Recuperation: 0x3380ff, Garde: 0x1aff4d };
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

const $ = (id) => document.getElementById(id);

// ---- Scène ----
const vue = $("vue");
const rendu = new THREE.WebGLRenderer({ antialias: true });
rendu.setPixelRatio(Math.min(window.devicePixelRatio, 2));
vue.appendChild(rendu.domElement);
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
const sol = new THREE.GridHelper(8, 16, 0x3a414d, 0x262b33);
scene.add(sol);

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

function ajuster() {
  const l = vue.clientWidth, h = vue.clientHeight;
  rendu.setSize(l, h, false);
  camera.aspect = l / Math.max(h, 1);
  camera.updateProjectionMatrix();
}
new ResizeObserver(ajuster).observe(vue);
ajuster();

// ---- État ----
let catalogue = null;
let modele = null; // { os: [{ decalage, voxels }] }
let clip = null; // { images_par_seconde, images: [...] }
let meshs = []; // un InstancedMesh par os
let image = 0;
let temps = 0; // en images, fractionnaire
let lecture = true;
const caches = new Map();
let generation = 0;

async function json(chemin) {
  const r = await fetch(chemin);
  if (!r.ok) throw new Error(`${chemin} : ${r.status} ${await r.text()}`);
  return r.json();
}

function montrerEtat(texte, erreur = false) {
  $("etat").textContent = texte;
  $("etat").className = erreur ? "erreur" : "";
}

// ---- Listes ----
function remplir(select, valeurs, courante) {
  select.replaceChildren(...valeurs.map(([id, libelle]) => {
    const o = document.createElement("option");
    o.value = id;
    o.textContent = libelle ?? id;
    return o;
  }));
  if (valeurs.some(([id]) => id === courante)) select.value = courante;
}

/// Les gestes d'un jeu d'armes : les siens, puis les ultimes des classes qui le jouent.
function gestesDe(jeu) {
  const j = catalogue.jeux.find((x) => x.id === jeu);
  const propres = j ? j.gestes : [];
  const ultimes = catalogue.classes.flatMap((c) => c.ultimes).filter((g) => g.jeu === jeu);
  return [...propres, ...ultimes];
}

function remplirGestes(courant) {
  const gestes = gestesDe($("jeu").value);
  remplir($("geste"), gestes.map((g) => [g.id, g.libelle]), courant);
}

function lireUrl() {
  const p = new URLSearchParams(location.search);
  return Object.fromEntries(["famille", "peuple", "sexe", "jeu", "geste", "image", "pause", "vitesse"]
    .filter((k) => p.has(k)).map((k) => [k, p.get(k)]));
}

function ecrireUrl() {
  const p = new URLSearchParams();
  for (const k of ["famille", "peuple", "sexe", "jeu", "geste"]) p.set(k, $(k).value);
  history.replaceState(null, "", `?${p}`);
}

// ---- Modèle ----
function viderModele() {
  for (const m of meshs) {
    if (!m) continue;
    racine.remove(m);
    m.material.dispose();
    m.dispose();
  }
  meshs = [];
}

const cube = new THREE.BoxGeometry(1, 1, 1);

function construireModele(m) {
  viderModele();
  const couleur = new THREE.Color();
  const mat = new THREE.Matrix4();
  m.os.forEach((os, i) => {
    if (os.voxels.length === 0) {
      meshs.push(null);
      return;
    }
    const mesh = new THREE.InstancedMesh(cube, new THREE.MeshLambertMaterial(), os.voxels.length);
    os.voxels.forEach((v, k) => {
      // Le voxel occupe [pos, pos + 1] ; le modèle est décalé de `decalage` par rapport à l'os.
      mat.makeTranslation(v.pos[0] + os.decalage[0] + 0.5, v.pos[1] + os.decalage[1] + 0.5, v.pos[2] + os.decalage[2] + 0.5);
      mesh.setMatrixAt(k, mat);
      mesh.setColorAt(k, couleur.setRGB(v.couleur[0] / 255, v.couleur[1] / 255, v.couleur[2] / 255, THREE.SRGBColorSpace));
    });
    mesh.matrixAutoUpdate = false;
    mesh.frustumCulled = false;
    racine.add(mesh);
    meshs.push(mesh);
  });
}

// ---- Image courante ----
const matOs = new THREE.Matrix4();

function genreDe(im) {
  const gu = im.zones.map((z) => z.genre.Gu).find(Boolean);
  return gu ? ["gu", gu] : ["phase", im.phase];
}

function couleurPhase(im) {
  const [type, valeur] = genreDe(im);
  const c = type === "gu" ? COULEUR_GU[valeur] : COULEUR_PHASE[valeur];
  return c ?? COULEUR_SANS_PHASE;
}

function hex(c) {
  return `#${c.toString(16).padStart(6, "0")}`;
}

function poserImage(n) {
  if (!clip) return;
  image = Math.max(0, Math.min(clip.images.length - 1, Math.round(n)));
  const im = clip.images[image];
  meshs.forEach((mesh, i) => {
    if (!mesh) return;
    matOs.fromArray(im.os[i]);
    mesh.matrix.copy(matOs);
  });
  // Hitboxes : segments relatifs au centre de la zone, dans le repère du jeu.
  let n_seg = 0;
  const c = new THREE.Color();
  if ($("hitboxes").checked) {
    for (const z of im.zones) {
      const genre = z.genre.Gu ? COULEUR_GU[z.genre.Gu] : COULEUR_VELOREN[z.genre];
      c.setHex(genre ?? 0xffffff);
      for (const [a, b] of z.segments) {
        if (n_seg >= MAX_SEGMENTS) break;
        for (let k = 0; k < 3; k++) {
          posHit[n_seg * 6 + k] = z.centre[k] + a[k];
          posHit[n_seg * 6 + 3 + k] = z.centre[k] + b[k];
        }
        colHit.set([c.r, c.g, c.b, c.r, c.g, c.b], n_seg * 6);
        n_seg++;
      }
    }
  }
  geoHit.setDrawRange(0, n_seg * 2);
  geoHit.attributes.position.needsUpdate = true;
  geoHit.attributes.color.needsUpdate = true;
  $("image").value = image;
  $("curseur").style.left = `${(image / Math.max(clip.images.length - 1, 1)) * 100}%`;
  const total = clip.images.length;
  const [type, valeur] = genreDe(im);
  const phase = type === "gu" ? `${valeur} (jeu de coups)` : (valeur ?? "aucune");
  $("texte").innerHTML =
    `<b>${im.etat}</b>${im.capacite ? ` · ${im.capacite}` : ""}<br>phase : ${phase}<br>` +
    `image ${image + 1} / ${total} · ${(image / clip.images_par_seconde).toFixed(2)} s sur ` +
    `${((total - 1) / clip.images_par_seconde).toFixed(2)} s`;
}

function construirePhases() {
  const barre = $("phases");
  for (const d of [...barre.querySelectorAll(".seg")]) d.remove();
  const n = clip.images.length;
  let debut = 0;
  for (let i = 1; i <= n; i++) {
    if (i < n && couleurPhase(clip.images[i]) === couleurPhase(clip.images[debut])) continue;
    const d = document.createElement("div");
    d.className = "seg";
    d.style.flex = `${i - debut} 0 0`;
    d.style.background = hex(couleurPhase(clip.images[debut]));
    d.title = `images ${debut + 1} à ${i}`;
    barre.insertBefore(d, $("curseur"));
    debut = i;
  }
}

// ---- Chargement ----
function requeteModele() {
  return `famille=${encodeURIComponent($("famille").value)}&peuple=${encodeURIComponent($("peuple").value)}` +
    `&sexe=${encodeURIComponent($("sexe").value)}&jeu=${encodeURIComponent($("jeu").value)}`;
}

async function charger() {
  const ma = ++generation;
  document.body.dataset.pret = "0";
  ecrireUrl();
  montrerEtat("Chargement...");
  try {
    const cleModele = requeteModele();
    if (!caches.has(cleModele)) caches.set(cleModele, await json(`/modele?${cleModele}`));
    const cleClip = `${cleModele}&geste=${encodeURIComponent($("geste").value)}`;
    if (!caches.has(cleClip)) caches.set(cleClip, await json(`/clip?${cleClip}`));
    if (ma !== generation) return;
    if (modele !== caches.get(cleModele)) {
      modele = caches.get(cleModele);
      construireModele(modele);
    }
    clip = caches.get(cleClip);
    $("image").max = clip.images.length - 1;
    construirePhases();
    temps = 0;
    poserImage(0);
    montrerEtat(`${clip.images.length} images à ${clip.images_par_seconde} par seconde.`);
    document.body.dataset.pret = "1";
  } catch (e) {
    montrerEtat(String(e.message ?? e), true);
    console.error(e);
  }
}

function pause(oui) {
  lecture = !oui;
  $("lecture").textContent = lecture ? "Pause" : "Lecture";
}

function pas(d) {
  pause(true);
  temps = image + d;
  poserImage(temps);
  temps = image;
}

// ---- Commandes ----
$("lecture").onclick = () => pause(lecture);
$("precedente").onclick = () => pas(-1);
$("suivante").onclick = () => pas(1);
$("image").oninput = (e) => {
  pause(true);
  temps = Number(e.target.value);
  poserImage(temps);
};
$("hitboxes").onchange = () => poserImage(image);
for (const id of ["famille", "peuple", "sexe"]) $(id).onchange = charger;
$("jeu").onchange = () => {
  remplirGestes();
  charger();
};
$("geste").onchange = charger;
window.addEventListener("keydown", (e) => {
  if (e.target instanceof HTMLSelectElement) return;
  if (e.key === "ArrowLeft") { e.preventDefault(); pas(-1); }
  else if (e.key === "ArrowRight") { e.preventDefault(); pas(1); }
  else if (e.key === " ") { e.preventDefault(); pause(lecture); }
});

// ---- Boucle ----
let derniere = performance.now();
function boucle(maintenant) {
  const dt = Math.min((maintenant - derniere) / 1000, 0.1);
  derniere = maintenant;
  if (lecture && clip && document.body.dataset.pret === "1") {
    temps += dt * clip.images_par_seconde * Number($("vitesse").value);
    if (temps >= clip.images.length) temps -= clip.images.length;
    if (Math.floor(temps) !== image) poserImage(Math.floor(temps));
  }
  controles.update();
  rendu.render(scene, camera);
  requestAnimationFrame(boucle);
}

// ---- Pilotage sans les mains (captures) ----
window.atelier = {
  get clip() { return clip; },
  get modele() { return modele; },
  pause,
  allerImage(n) {
    pause(true);
    temps = n;
    poserImage(n);
    temps = image;
  },
  /// Premier indice d'image dont la phase (ou le genre GU) est `nom` (`Action`, `Frappe`...).
  trouverPhase(nom) {
    return clip.images.findIndex((im) => {
      const [, valeur] = genreDe(im);
      return valeur === nom;
    });
  },
  /// Change un ou plusieurs choix (`peuple`, `sexe`, `jeu`, `geste`) et recharge.
  async choisir(choix = {}) {
    for (const k of ["famille", "peuple", "sexe"]) if (choix[k] !== undefined) $(k).value = choix[k];
    if (choix.jeu !== undefined) {
      $("jeu").value = choix.jeu;
      remplirGestes(choix.geste);
    } else if (choix.geste !== undefined) $("geste").value = choix.geste;
    await charger();
  },
};

async function demarrer() {
  try {
    const url = lireUrl();
    const famille = url.famille;
    catalogue = await json(famille ? `/catalogue?famille=${encodeURIComponent(famille)}` : "/catalogue");
    remplir($("famille"), [[famille ?? "humanoides", famille ?? "humanoides"]], famille);
    remplir($("peuple"), catalogue.peuples.map((p) => [p.id, p.id]), url.peuple);
    remplir($("sexe"), catalogue.sexes.map((s) => [s.id, s.id]), url.sexe);
    remplir($("jeu"), catalogue.jeux.map((j) => [j.id, j.nom ?? j.id]), url.jeu);
    remplirGestes(url.geste);
    if (url.vitesse) $("vitesse").value = url.vitesse;
    if (url.pause) pause(true);
    requestAnimationFrame(boucle);
    await charger();
    if (url.image !== undefined) window.atelier.allerImage(Number(url.image));
  } catch (e) {
    montrerEtat(String(e.message ?? e), true);
    console.error(e);
  }
}
demarrer();
