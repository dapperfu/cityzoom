import init, {
  parse_share,
  build_share,
  randomize_view,
  random_pool_names,
} from "./pkg/cityzoom_web.js";

const CLOSE_PX = 15;
const MIN_RADIUS = 20;
const LINE = { color: "#0088ff", weight: 4 };
const HALO = { color: "white", weight: 8 };
const FILL = { fillColor: "#0088ff", fillOpacity: 0.2 };

const maps = [];
const layers = [];
let view = null;
let applying = false;
let draw = null;
let copyTimer = null;

function toast(message) {
  const el = document.getElementById("toast");
  el.textContent = message;
  el.classList.add("visible");
  setTimeout(() => el.classList.remove("visible"), 3000);
}

function paneCount() {
  return view.count === "Four" ? 4 : 2;
}

function syncUrl() {
  const url = build_share(JSON.stringify(view));
  const hash = url.includes("#") ? url.slice(url.indexOf("#")) : "";
  const q = url.slice(url.indexOf("?"));
  const local = window.location.pathname + q.split("#")[0] + hash;
  history.replaceState(null, "", local);
}

function readMapsIntoView() {
  const zoom = maps[0].getZoom();
  view.zoom = zoom;
  for (let i = 0; i < paneCount(); i++) {
    const c = maps[i].getCenter();
    view.panes[i].center = { lat: Number(c.lat.toFixed(5)), lon: Number(c.lng.toFixed(5)) };
  }
}

function pushAnnotations(index) {
  const group = layers[index];
  view.panes[index].annotations = { segments: group.segments, circles: group.circles };
  syncUrl();
}

function renderAnnotations(index) {
  const map = maps[index];
  const group = layers[index];
  group.drawn.forEach((layer) => map.removeLayer(layer));
  group.drawn = [];
  const notes = view.panes[index].annotations || { segments: [], circles: [] };
  group.segments = notes.segments || [];
  group.circles = notes.circles || [];
  for (const seg of group.segments) {
    const latlngs = seg.map((p) => [p.lat, p.lon]);
    const closed =
      seg.length >= 4 &&
      seg[0].lat === seg[seg.length - 1].lat &&
      seg[0].lon === seg[seg.length - 1].lon;
    if (closed) {
      group.drawn.push(L.polygon(latlngs, { ...HALO, ...FILL }).addTo(map));
      group.drawn.push(L.polygon(latlngs, { ...LINE, ...FILL }).addTo(map));
    }
    group.drawn.push(L.polyline(latlngs, HALO).addTo(map));
    group.drawn.push(L.polyline(latlngs, LINE).addTo(map));
  }
  for (const circle of group.circles) {
    const center = [circle.center.lat, circle.center.lon];
    group.drawn.push(L.circle(center, { radius: circle.radius_m, ...HALO, ...FILL }).addTo(map));
    group.drawn.push(L.circle(center, { radius: circle.radius_m, ...LINE, ...FILL }).addTo(map));
  }
}

let syncGesture = null;

function syncDragEnabled() {
  const box = document.getElementById("sync-drag");
  return Boolean(box && box.checked);
}

function panOthersBySamePixels(index, centers) {
  const map = maps[index];
  const zoom = map.getZoom();
  const start = map.project(centers[index], zoom);
  const now = map.project(map.getCenter(), zoom);
  const dx = now.x - start.x;
  const dy = now.y - start.y;
  if (dx === 0 && dy === 0) return;
  applying = true;
  for (let j = 0; j < maps.length; j++) {
    if (j === index) continue;
    const origin = maps[j].project(centers[j], zoom);
    const next = maps[j].unproject(origin.add(L.point(dx, dy)), zoom);
    maps[j].setView(next, zoom, { animate: false });
  }
  applying = false;
}

function layout() {
  syncGesture = null;
  const root = document.getElementById("maps");
  const wide = window.innerWidth >= window.innerHeight;
  root.className = paneCount() === 4 ? "n4" : wide ? "n2 wide" : "n2 tall";
  document.getElementById("panes2").classList.toggle("active", paneCount() === 2);
  document.getElementById("panes4").classList.toggle("active", paneCount() === 4);
  root.innerHTML = "";
  maps.length = 0;
  layers.length = 0;
  for (let i = 0; i < paneCount(); i++) {
    const wrap = document.createElement("div");
    wrap.className = "map-wrap";
    const div = document.createElement("div");
    div.className = "map";
    div.id = "map" + i;
    wrap.appendChild(div);
    const tools = document.createElement("div");
    tools.className = "tools";
    tools.innerHTML =
      '<button type="button" data-tool="line">Line</button>' +
      '<button type="button" data-tool="circle">Circle</button>';
    wrap.appendChild(tools);
    root.appendChild(wrap);
    const center = view.panes[i].center;
    const map = L.map(div, { zoomControl: true }).setView([center.lat, center.lon], view.zoom);
    L.tileLayer("https://{s}.tile.openstreetmap.org/{z}/{x}/{y}.png", {
      attribution: '<a href="https://www.openstreetmap.org/copyright">OpenStreetMap</a>',
      maxZoom: 19,
    }).addTo(map);
    L.control.scale().addTo(map);
    addSearch(wrap, map);
    maps.push(map);
    layers.push({ segments: [], circles: [], drawn: [], preview: [] });
    renderAnnotations(i);
    wireDraw(i, tools);
    map.on("zoomend", () => {
      if (applying) return;
      const z = map.getZoom();
      applying = true;
      maps.forEach((other) => {
        if (other.getZoom() !== z) other.setZoom(z);
      });
      applying = false;
      readMapsIntoView();
      syncUrl();
    });
    map.on("dragstart", () => {
      if (!syncDragEnabled()) return;
      syncGesture = {
        index: i,
        centers: maps.map((m) => m.getCenter()),
      };
    });
    map.on("move", () => {
      if (!syncGesture || syncGesture.index !== i || applying) return;
      if (!syncDragEnabled()) {
        syncGesture = null;
        return;
      }
      panOthersBySamePixels(i, syncGesture.centers);
    });
    map.on("moveend", () => {
      if (applying) return;
      if (syncGesture && syncGesture.index === i) {
        panOthersBySamePixels(i, syncGesture.centers);
        syncGesture = null;
      }
      readMapsIntoView();
      syncUrl();
    });
  }
  setTimeout(() => maps.forEach((m) => m.invalidateSize()), 0);
}

function addSearch(wrap, map) {
  const box = document.createElement("div");
  box.className = "search";
  const input = document.createElement("input");
  input.type = "text";
  input.placeholder = "Search for a location";
  input.setAttribute("aria-label", "Search for a location");
  const clear = document.createElement("button");
  clear.type = "button";
  clear.className = "search-clear";
  clear.textContent = "\u00d7";
  clear.title = "Clear search";
  const results = document.createElement("ul");
  results.className = "search-results";
  box.append(input, clear, results);
  wrap.appendChild(box);
  L.DomEvent.disableClickPropagation(box);
  L.DomEvent.disableScrollPropagation(box);
  /*
   * Purpose: Jump this map to the browser location from the address row.
   * Rationale: A crosshair the same height as the address bar replaces the Location label.
   * Assumptions: The wrap is the positioned map frame, and useLocation still pans this map.
   * Constraints: The control stays a 30px icon and does not change the geolocation call.
   * Reference: plans/20261215_195646_zoom-and-locate-icons.md
   */
  const locate = document.createElement("button");
  locate.type = "button";
  locate.className = "locate";
  locate.title = "Use my location";
  locate.setAttribute("aria-label", "Use my location");
  locate.innerHTML =
    '<svg xmlns="http://www.w3.org/2000/svg" width="18" height="18" viewBox="0 0 24 24" aria-hidden="true">' +
    '<circle cx="12" cy="12" r="6" fill="none" stroke="currentColor" stroke-width="2"/>' +
    '<path d="M12 2v4M12 18v4M2 12h4M18 12h4" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round"/>' +
    "</svg>";
  locate.addEventListener("click", (event) => {
    event.preventDefault();
    useLocation(map);
  });
  wrap.appendChild(locate);
  L.DomEvent.disableClickPropagation(locate);
  L.DomEvent.disableScrollPropagation(locate);

  clear.addEventListener("click", (event) => {
    event.preventDefault();
    input.value = "";
    results.replaceChildren();
    input.focus();
  });

  async function runSearch() {
    const query = input.value.trim();
    results.replaceChildren();
    if (query.length < 2) return;
    let hits;
    try {
      hits = await searchPlaces(query);
    } catch {
      toast("Search failed");
      return;
    }
    if (!hits.length) {
      toast("No results");
      return;
    }
    for (const hit of hits) {
      const item = document.createElement("li");
      item.textContent = hit.label;
      item.addEventListener("click", (event) => {
        event.preventDefault();
        map.setView([hit.lat, hit.lon], map.getZoom());
        input.value = hit.label;
        results.replaceChildren();
      });
      results.appendChild(item);
    }
  }

  input.addEventListener("keydown", (event) => {
    event.stopPropagation();
    if (event.key !== "Enter") return;
    event.preventDefault();
    runSearch().then(() => {
      const first = results.querySelector("li");
      if (first) first.click();
    });
  });
  let pending = null;
  input.addEventListener("input", () => {
    clearTimeout(pending);
    pending = setTimeout(runSearch, 350);
  });
}

async function searchPlaces(query) {
  const encoded = encodeURIComponent(query);
  const nominatim = await fetch(
    "https://nominatim.openstreetmap.org/search?format=jsonv2&limit=5&q=" + encoded,
    { headers: { Accept: "application/json" } }
  );
  if (nominatim.ok) {
    const body = await nominatim.json();
    if (Array.isArray(body) && body.length) {
      return body.map((hit) => ({
        label: hit.display_name,
        lat: Number(hit.lat),
        lon: Number(hit.lon),
      }));
    }
  }
  const photon = await fetch("https://photon.komoot.io/api/?limit=5&q=" + encoded);
  if (!photon.ok) throw new Error(String(photon.status));
  const data = await photon.json();
  return (data.features || []).map((feature) => {
    const props = feature.properties || {};
    const label = [props.name, props.street, props.city, props.state, props.country]
      .filter(Boolean)
      .join(", ");
    return {
      label,
      lon: feature.geometry.coordinates[0],
      lat: feature.geometry.coordinates[1],
    };
  });
}

function useLocation(map) {
  if (!navigator.geolocation) {
    toast("Geolocation is not supported");
    return;
  }
  navigator.geolocation.getCurrentPosition(
    (pos) => {
      map.setView([pos.coords.latitude, pos.coords.longitude], map.getZoom());
    },
    () => toast("Could not get location")
  );
}

function clearPreview(index) {
  const map = maps[index];
  const group = layers[index];
  group.preview.forEach((layer) => map.removeLayer(layer));
  group.preview = [];
}

function wireDraw(index, tools) {
  tools.querySelectorAll("button").forEach((btn) => {
    btn.addEventListener("click", (ev) => {
      ev.stopPropagation();
      const tool = btn.dataset.tool;
      const same = draw && draw.index === index && draw.tool === tool;
      tools.querySelectorAll("button").forEach((b) => b.classList.remove("active"));
      if (same) {
        if (tool === "line") finishLine(index);
        draw = null;
        return;
      }
      draw = { index, tool, points: [], center: null };
      btn.classList.add("active");
    });
  });
  const map = maps[index];
  map.on("click", (e) => onClick(index, e));
  map.on("mousemove", (e) => onMove(index, e));
  map.on("dblclick", (e) => {
    if (!draw || draw.index !== index || draw.tool !== "line") return;
    L.DomEvent.stop(e);
    finishLine(index);
  });
}

function onClick(index, e) {
  if (!draw || draw.index !== index) return;
  L.DomEvent.preventDefault(e);
  const map = maps[index];
  if (draw.tool === "circle") {
    if (!draw.center) {
      draw.center = e.latlng;
      return;
    }
    const radius = Math.max(MIN_RADIUS, draw.center.distanceTo(e.latlng));
    layers[index].circles.push({
      center: { lat: draw.center.lat, lon: draw.center.lng },
      radius_m: radius,
    });
    clearPreview(index);
    draw = null;
    view.panes[index].annotations.circles = layers[index].circles;
    view.panes[index].annotations.segments = layers[index].segments;
    renderAnnotations(index);
    syncUrl();
    return;
  }
  if (draw.points.length >= 2) {
    const first = map.latLngToContainerPoint(draw.points[0]);
    const here = map.latLngToContainerPoint(e.latlng);
    const dx = here.x - first.x;
    const dy = here.y - first.y;
    if (dx * dx + dy * dy <= CLOSE_PX * CLOSE_PX) {
      draw.points.push(draw.points[0]);
      finishLine(index);
      return;
    }
  }
  draw.points.push(e.latlng);
}

function onMove(index, e) {
  if (!draw || draw.index !== index) return;
  const map = maps[index];
  clearPreview(index);
  if (draw.tool === "circle" && draw.center) {
    const radius = draw.center.distanceTo(e.latlng);
    layers[index].preview.push(
      L.circle(draw.center, { radius, ...LINE, dashArray: "5,5" }).addTo(map)
    );
    return;
  }
  if (draw.points.length >= 1) {
    const pts = draw.points.concat([e.latlng]);
    layers[index].preview.push(L.polyline(pts, { ...HALO, dashArray: "5,5" }).addTo(map));
    layers[index].preview.push(L.polyline(pts, { ...LINE, dashArray: "5,5" }).addTo(map));
  }
}

function finishLine(index) {
  if (!draw || draw.points.length < 2) {
    draw = null;
    clearPreview(index);
    return;
  }
  layers[index].segments.push(
    draw.points.map((p) => ({ lat: p.lat, lon: p.lng }))
  );
  clearPreview(index);
  draw = null;
  view.panes[index].annotations.segments = layers[index].segments;
  view.panes[index].annotations.circles = layers[index].circles;
  renderAnnotations(index);
  syncUrl();
}

document.addEventListener("keydown", (e) => {
  if (e.key !== "Escape" || !draw) return;
  if (draw.tool === "circle") {
    clearPreview(draw.index);
    draw = null;
    return;
  }
  finishLine(draw.index);
});

function applyParsed(parsed) {
  view = parsed.view;
  if (parsed.annotations_invalid) toast("Invalid map annotations.");
  layout();
}

document.getElementById("panes2").addEventListener("click", () => {
  view.count = "Two";
  layout();
  syncUrl();
});
document.getElementById("panes4").addEventListener("click", () => {
  view.count = "Four";
  layout();
  syncUrl();
});
function fillRandomPools() {
  const select = document.getElementById("random-pool");
  const names = JSON.parse(random_pool_names());
  for (const name of names) {
    const option = document.createElement("option");
    option.value = name;
    option.textContent = name;
    select.appendChild(option);
  }
}

function selectedPool() {
  return document.getElementById("random-pool").value || "Michigan";
}

// Purpose: Draw a pick that can reach every league combination.
// Rationale: Four-pane NFL has 35960 combinations, and a pick below 1000 only reaches the alphabetically earliest teams.
// Assumptions: randomize_view accepts a u32, and crypto.getRandomValues is available in the browser.
// Constraints: The value stays inside the u32 range the wasm export accepts.
// Reference: plans/20261211_230452_league-stadium-pools.md
function randomPick() {
  const values = new Uint32Array(1);
  crypto.getRandomValues(values);
  return values[0];
}

document.getElementById("randomize").addEventListener("click", () => {
  const pick = randomPick();
  const next = JSON.parse(randomize_view(JSON.stringify(view), selectedPool(), pick));
  view = next.view;
  toast(next.name);
  layout();
  syncUrl();
});
document.getElementById("copy").addEventListener("click", async () => {
  const url = build_share(JSON.stringify(view));
  try {
    await navigator.clipboard.writeText(url);
    const btn = document.getElementById("copy");
    btn.textContent = "Copied!";
    clearTimeout(copyTimer);
    copyTimer = setTimeout(() => {
      btn.textContent = "Copy URL";
    }, 10000);
  } catch {
    toast(url);
  }
});

window.addEventListener("resize", () => {
  if (view) layout();
});

await init();
fillRandomPools();
applyParsed(JSON.parse(parse_share(window.location.href)));
