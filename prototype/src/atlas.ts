import { esc } from "./components.js";
import type { Subject } from "./model.js";

export type AtlasView = "flat" | "tilted";
type Camera = { yaw: number; tilt: number };
type Point = { x: number; y: number; z: number };
type Segment = readonly [Point, Point];
type Edge = readonly [string, string];

const width = 680;
const height = 420;
const center = { x: width / 2, y: height / 2 };
const cameras: Record<AtlasView, Camera> = {
  flat: { yaw: 0, tilt: 0 },
  tilted: { yaw: -0.16, tilt: 0.91 },
};

const floor = [
  { x: -266, y: -164, z: 0 },
  { x: 266, y: -164, z: 0 },
  { x: 266, y: 164, z: 0 },
  { x: -266, y: 164, z: 0 },
];
const grid: Segment[] = [];
for (let x = -240; x <= 240; x += 60) {
  grid.push([
    { x, y: -164, z: 0 },
    { x, y: 164, z: 0 },
  ]);
}
for (let y = -135; y <= 135; y += 45) {
  grid.push([
    { x: -266, y, z: 0 },
    { x: 266, y, z: 0 },
  ]);
}

function toWorld(subject: Subject): Point {
  return {
    x: (subject.x - 335) * 0.98,
    y: (subject.y - 224) * 0.87,
    z: subject.z,
  };
}

function orthographic(point: Point, camera: Camera) {
  const cosYaw = Math.cos(camera.yaw);
  const sinYaw = Math.sin(camera.yaw);
  const rotatedX = point.x * cosYaw - point.y * sinYaw;
  const rotatedY = point.x * sinYaw + point.y * cosYaw;
  // The view rotates in space while its scale stays independent of depth.
  return {
    x: center.x + rotatedX,
    y:
      center.y +
      rotatedY * Math.cos(camera.tilt) -
      point.z * Math.sin(camera.tilt) +
      35 * Math.sin(camera.tilt),
  };
}

export function graphMarkup(
  subjects: Subject[],
  edges: Edge[],
  selected: string,
) {
  return `<svg viewBox="0 0 ${width} ${height}" class="atlas-svg"
      aria-label="Interactive concept graph" data-atlas-scene>
    <polygon class="atlas-floor-depth" aria-hidden="true"></polygon>
    <polygon class="atlas-floor" aria-hidden="true"></polygon>
    <g aria-hidden="true" class="scene-grid">${grid.map(() => "<line />").join("")}</g>
    <g aria-hidden="true">${subjects.map(() => '<line class="scene-stem" />').join("")}</g>
    <g aria-hidden="true">${subjects.map(() => '<ellipse class="scene-foot" rx="7" ry="3" />').join("")}</g>
    <g aria-hidden="true">${edges
      .map(
        (edge) =>
          `<line class="scene-link${edge.includes(selected) ? " selected" : ""}" />`,
      )
      .join("")}</g>
    ${subjects
      .map((subject) => {
        const active = subject.id === selected;
        return `<g class="graph-node${active ? " focused" : ""}" role="button" tabindex="0"
          aria-label="Inspect ${esc(subject.name)}" aria-pressed="${active}"
          data-action="focus" data-value="${esc(subject.id)}">
        <circle class="node-halo" r="18" fill="${subject.color}" />
        <circle class="node-hit" r="24" fill="transparent" />
        <circle class="node-core" r="${active ? 10 : 7}" fill="${subject.color}" />
        <text class="node-label" y="31" text-anchor="middle">${esc(subject.name)}</text>
      </g>`;
      })
      .join("")}
  </svg>`;
}

export function mountAtlas(
  svg: SVGSVGElement,
  subjects: Subject[],
  edges: Edge[],
  view: AtlasView,
) {
  const floorTop = svg.querySelector<SVGPolygonElement>(".atlas-floor")!;
  const floorDepth =
    svg.querySelector<SVGPolygonElement>(".atlas-floor-depth")!;
  const gridLines = svg.querySelectorAll<SVGLineElement>(".scene-grid line");
  const edgeLines = svg.querySelectorAll<SVGLineElement>(".scene-link");
  const stems = svg.querySelectorAll<SVGLineElement>(".scene-stem");
  const feet = svg.querySelectorAll<SVGEllipseElement>(".scene-foot");
  const nodes = svg.querySelectorAll<SVGGElement>(".graph-node");
  const world = subjects.map(toWorld);
  const index = new Map(subjects.map((subject, i) => [subject.id, i]));
  const motion = matchMedia("(prefers-reduced-motion: reduce)");

  let current = cameras[view];
  let frame = 0;

  function line(
    element: SVGLineElement,
    start: ReturnType<typeof orthographic>,
    end: ReturnType<typeof orthographic>,
  ) {
    element.setAttribute("x1", String(start.x));
    element.setAttribute("y1", String(start.y));
    element.setAttribute("x2", String(end.x));
    element.setAttribute("y2", String(end.y));
  }

  function positions(points: Point[], camera: Camera) {
    return points
      .map((point) => orthographic(point, camera))
      .map((point) => `${point.x},${point.y}`)
      .join(" ");
  }

  function draw(camera: Camera) {
    current = camera;
    const depth = Math.sin(camera.tilt);
    floorTop.setAttribute("points", positions(floor, camera));
    floorDepth.setAttribute(
      "points",
      positions(
        floor.map((point) => ({ ...point, z: -15 })),
        camera,
      ),
    );
    svg.style.setProperty("--atlas-depth", String(depth));
    grid.forEach(([start, end], i) => {
      line(
        gridLines[i],
        orthographic(start, camera),
        orthographic(end, camera),
      );
    });

    const locations = world.map((point) => orthographic(point, camera));
    world.forEach((point, i) => {
      const base = orthographic({ ...point, z: 0 }, camera);
      const top = locations[i];
      line(stems[i], base, top);
      feet[i].setAttribute("cx", String(base.x));
      feet[i].setAttribute("cy", String(base.y));
      nodes[i].setAttribute("transform", `translate(${top.x} ${top.y})`);
    });
    edges.forEach(([a, b], i) => {
      line(edgeLines[i], locations[index.get(a)!], locations[index.get(b)!]);
    });
  }

  draw(current);

  return {
    dispose() {
      cancelAnimationFrame(frame);
    },
    setView(view: AtlasView) {
      cancelAnimationFrame(frame);
      const to = cameras[view];
      if (motion.matches) {
        draw(to);
        return;
      }
      const from = current;
      const start = performance.now();
      function step(now: number) {
        const progress = Math.max(0, Math.min(1, (now - start) / 380));
        const eased = 1 - (1 - progress) ** 3;
        draw({
          yaw: from.yaw + (to.yaw - from.yaw) * eased,
          tilt: from.tilt + (to.tilt - from.tilt) * eased,
        });
        if (progress < 1) frame = requestAnimationFrame(step);
      }
      frame = requestAnimationFrame(step);
    },
  };
}
