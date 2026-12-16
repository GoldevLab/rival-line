import * as THREE from "three";
import { GLTFLoader } from "three/addons/loaders/GLTFLoader.js";
import { VRMLoaderPlugin, VRMUtils } from "@pixiv/three-vrm";

// Distinct sample from Lumen Hall's twist sample — different look for independence.
const VRM_URL =
  "https://cdn.jsdelivr.net/gh/vrm-c/UniVRM@v0.128.1/Tests/Models/Alicia_vrm-0.51/AliciaSolid_vrm-0.51.vrm";

const canvas = document.querySelector("#vrm-canvas");
const status = document.querySelector("#status");
const renderer = new THREE.WebGLRenderer({ canvas, antialias: true, alpha: true });
renderer.setPixelRatio(Math.min(devicePixelRatio, 2));
renderer.setSize(canvas.clientWidth || 420, 520, false);
renderer.outputColorSpace = THREE.SRGBColorSpace;

const scene = new THREE.Scene();
const camera = new THREE.PerspectiveCamera(28, (canvas.clientWidth || 420) / 520, 0.1, 20);
camera.position.set(0, 1.35, 2.15);
scene.add(new THREE.AmbientLight(0xffaacc, 0.6));
const key = new THREE.DirectionalLight(0xffffff, 1.15);
key.position.set(-1, 2, 2);
scene.add(key);

const loader = new GLTFLoader();
loader.register((p) => new VRMLoaderPlugin(p));

let vrm = null;
try {
  const gltf = await loader.loadAsync(VRM_URL);
  vrm = gltf.userData.vrm;
  VRMUtils.removeUnnecessaryVertices(gltf.scene);
  VRMUtils.removeUnnecessaryJoints(gltf.scene);
  VRMUtils.rotateVRM0(vrm);
  // Tint-ish pose offset to feel different from Lumen's host presentation.
  vrm.scene.rotation.y = Math.PI + 0.15;
  vrm.scene.position.x = 0.05;
  scene.add(vrm.scene);
  status.textContent = "Kai companion ready — place the call.";
} catch (e) {
  console.error(e);
  status.textContent = "Avatar optional. Voice still works without it.";
}

const clock = new THREE.Clock();
function tick() {
  const dt = clock.getDelta();
  const t = clock.elapsedTime;
  if (vrm) {
    vrm.scene.rotation.y = Math.PI + 0.15 + Math.sin(t * 0.7) * 0.12;
    vrm.scene.position.y = Math.sin(t * 3) * 0.02;
    try {
      vrm.expressionManager?.setValue("angry", 0.25 + Math.abs(Math.sin(t)) * 0.2);
      vrm.expressionManager?.setValue("happy", 0.05);
    } catch {}
    vrm.update(dt);
  }
  renderer.render(scene, camera);
  requestAnimationFrame(tick);
}
tick();
