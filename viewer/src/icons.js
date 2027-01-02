// Small pictures of things, taken from their real form in the land.
import * as THREE from 'three';
import { shapeOf, thingMaterial } from './shapes.js';

const SIDE = 112;
let gl, scene, camera, mesh;
const ready = new Map();

export function iconOf(k, history) {
  if (k < 0 || !history.kinds[k]) return '';
  if (ready.has(k)) return ready.get(k);
  if (!gl) {
    gl = new THREE.WebGLRenderer({ alpha: true, antialias: true, preserveDrawingBuffer: true });
    gl.setSize(SIDE, SIDE, false);
    gl.toneMapping = THREE.ACESFilmicToneMapping;
    scene = new THREE.Scene();
    const sun = new THREE.DirectionalLight('#fff1dc', 3.4);
    sun.position.set(2, 4, 3);
    scene.add(sun, new THREE.HemisphereLight('#dff0ff', '#8a7a60', 2));
    camera = new THREE.PerspectiveCamera(28, 1, 0.1, 50);
    mesh = new THREE.Mesh(new THREE.BufferGeometry(), thingMaterial.clone());
    mesh.material.onBeforeCompile = thingMaterial.onBeforeCompile;
    scene.add(mesh);
  }
  const { geo } = shapeOf(k, history);
  geo.computeBoundingSphere();
  const { center, radius } = geo.boundingSphere;
  mesh.geometry = geo;
  camera.position.set(center.x + radius * 2.3, center.y + radius * 2, center.z + radius * 3.3);
  camera.lookAt(center);
  gl.render(scene, camera);
  const url = gl.domElement.toDataURL();
  geo.dispose();
  ready.set(k, url);
  return url;
}
export const forgetIcons = () => ready.clear();
