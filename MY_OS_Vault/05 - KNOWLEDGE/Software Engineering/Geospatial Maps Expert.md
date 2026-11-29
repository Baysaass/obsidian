---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (vibes-plug/geospatial-maps-expert)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/software-engineering
---

# Geospatial Maps Expert

## Гол санаа
**Geospatial Maps Expert** нь орчин үеийн веб болон мобайл аппликейшнд интерактив вектор газрын зураг (**MapLibre GL JS**, **Mapbox GL JS v3**, **Leaflet**, **Google Maps Platform**), их хэмжээний дүрслэл (**deck.gl**), клиент талын маркер бүлэглэл (**Supercluster**), мөн **PostgreSQL/PostGIS** орон зайн өгөгдлийн сангийн оновчтой хайлтыг интеграцчилах стандарт аргачлал юм. Энэ нь мянга мянган цэгэн өгөгдлийг 60fps хурдтай дүрслэх, мөн P99 $< 25\text{ms}$ хоцрогдолтой радиус болон геодезик зай тооцоолох боломжийг бүрдүүлдэг.

## Дэлгэрэнгүй

### 1. PostGIS орон зайн өгөгдлийн сан ба радиус хайлт
PostgreSQL дээр орон зайн хайлт хийхдээ `GEOMETRY(Point, 4326)` төрөл дээр заавал **GiST** индекс үүсгэж, дэлхийн бөмбөрцгийн бодит зайг метрээр тооцохдоо `::geography` руу хөрвүүлнэ:

```sql
CREATE EXTENSION IF NOT EXISTS postgis;

CREATE TABLE IF NOT EXISTS merchant_locations (
  id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
  name VARCHAR(255) NOT NULL,
  address TEXT,
  geom GEOMETRY(Point, 4326) NOT NULL,
  created_at TIMESTAMPTZ DEFAULT NOW()
);

-- Sub-millisecond радиус хайлтад зориулсан GiST орон зайн индекс
CREATE INDEX IF NOT EXISTS idx_merchant_geom ON merchant_locations USING GIST (geom);

-- Хэрэглэгчийн координатаас 5,000м (5 км) доторх хамгийн ойр цэгүүдийг олох
SELECT 
  id, 
  name, 
  address,
  ST_Y(geom::geometry) AS latitude,
  ST_X(geom::geometry) AS longitude,
  ROUND(ST_Distance(geom::geography, ST_SetSRID(ST_MakePoint(:userLng, :userLat), 4326)::geography)::numeric, 1) AS distance_meters
FROM merchant_locations
WHERE ST_DWithin(geom::geography, ST_SetSRID(ST_MakePoint(:userLng, :userLat), 4326)::geography, 5000)
ORDER BY distance_meters ASC
LIMIT 20;
```

### 2. MapLibre GL JS + Supercluster React бүрэлдэхүүн
Лицензийн төлбөргүй open-source **MapLibre GL JS** болон встроен **Supercluster** (`cluster: true`) ашиглан олон цэгийг DOM ачаалалгүй WebGL давхаргаар зурна:

```tsx
'use client';

import { useEffect, useRef } from 'react';
import maplibregl from 'maplibre-gl';
import 'maplibre-gl/dist/maplibre-gl.css';

interface StorePoint {
  id: string;
  name: string;
  lng: number;
  lat: number;
}

export function StoreLocatorMap({ stores }: { stores: StorePoint[] }) {
  const mapContainer = useRef<HTMLDivElement>(null);
  const mapRef = useRef<maplibregl.Map | null>(null);

  useEffect(() => {
    if (!mapContainer.current) return;

    const map = new maplibregl.Map({
      container: mapContainer.current,
      style: 'https://tiles.openfreemap.org/styles/liberty',
      center: [106.8456, -6.2088],
      zoom: 12,
    });

    map.addControl(new maplibregl.NavigationControl(), 'top-right');

    map.on('load', () => {
      map.addSource('stores', {
        type: 'geojson',
        data: {
          type: 'FeatureCollection',
          features: stores.map((s) => ({
            type: 'Feature',
            geometry: { type: 'Point', coordinates: [s.lng, s.lat] },
            properties: { id: s.id, name: s.name },
          })),
        },
        cluster: true,
        clusterMaxZoom: 14,
        clusterRadius: 50,
      });

      map.addLayer({
        id: 'clusters',
        type: 'circle',
        source: 'stores',
        filter: ['has', 'point_count'],
        paint: {
          'circle-color': '#059669',
          'circle-radius': ['step', ['get', 'point_count'], 18, 10, 24, 50, 30],
        },
      });

      map.addLayer({
        id: 'unclustered-point',
        type: 'circle',
        source: 'stores',
        filter: ['!', ['has', 'point_count']],
        paint: {
          'circle-color': '#2563eb',
          'circle-radius': 8,
          'circle-stroke-width': 2,
          'circle-stroke-color': '#ffffff',
        },
      });
    });

    mapRef.current = map;
    return () => map.remove(); // WebGL context leak-ээс сэргийлэх цэвэрлэгээ
  }, [stores]);

  return <div ref={mapContainer} className="h-[500px] w-full rounded-xl border border-slate-200 overflow-hidden" />;
}
```

### 3. Заавал мөрдөх инвариантууд (Hard Guardrails)
1. **Mandatory PostGIS Spatial GiST Index**: `geometry(Point, 4326)` эсвэл `geography` багана бүр заавал `USING GIST (geom)` индекстэй байна; бүтэн хүснэгт скан хийх индексийгүй хайлтыг хатуу хориглоно.
2. **Deterministic Coordinate Order (`[longitude, latitude]`)**: GeoJSON, `ST_MakePoint(lng, lat)`, болон MapLibre/Mapbox төвийн координатууд бүгд `[уртраг, өргөрөг]` (X, Y) дарааллыг хатуу баримтална; `[lat, lng]` болгон эргүүлэхийг хориглоно.
3. **Client-Side Marker Clustering**: 50-аас олон динамик цэгтэй газрын зураг заавал WebGL clustering эсвэл Supercluster ашиглана; олон unclustered DOM маркер зурахыг хориглоно.
4. **Dynamic Lazy-Loading & WebGL Cleanup**: MapLibre, Mapbox, deck.gl, Leaflet зэрэг хүнд рендерерүүдийг SSR-гүйгээр (`next/dynamic` + `ssr: false`) ачаалж, `useEffect` unmount үед заавал `map.remove()` дуудаж WebGL context leak-ээс сэргийлнэ.

### 4. Системийн уялдаа, CLI ба NFR шаардлага
- **Blue-Ocean Synergy**: `reactive-sync-engine-expert`, `fga-rebac-authorization-expert`, `formal-spec-z3-verifier`, `zero-tech-debt-auditor`-тай хослуулан PostgreSQL RLS, B-Tree гадаад түлхүүрийн индекс, болон `vibes db:eval` DDL шалгалтыг заавал хангана.
- **NFR Зорилт**: P99 орон зайн хайлтын хоцрогдол `< 25ms`, 60fps гөлгөр zoom/pan, 0 WebGL context leak.
- **SaaT CLI & MCP**: `vibes skill exec geospatial-maps-expert <audit|eval|verify|generate|blueprint>` | MCP: `vibes_skill_dispatch`, `vibes_ast_query`, `vibes_compile_cache`, `vibes_optimize_budget`, `vibes_verify_gate`.

## Практикт хэрэглэх нь
- **Хэзээ ашиглах**:
  - React, Next.js болон мобайл апп-д интерактив вектор газрын зураг, GeoJSON зам, heatmap нэмэх үед.
  - *"5 км доторх салбаруудыг олох"* гэх мэт радиуст суурилсан хайлтыг PostGIS (`ST_DWithin`, `ST_Distance`, `ST_MakePoint`) дээр хэрэгжүүлэх үед.
  - Олон мянган байршлын маркерыг браузер гацаахгүйгээр Supercluster ашиглан нэгтгэж харуулах үед.
- **Хэрэгжүүлэх зөвлөмж**: Drizzle эсвэл Prisma ORM-тэй хамт ашиглахдаа raw SQL-ээр `ST_SetSRID(ST_MakePoint($1, $2), 4326)::geography` параметржүүлсэн квери бичиж, SQL injection-ээс хамгаална.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/Software Engineering]]
- [[Database ORM Expert]]
- [[Senior Frontend]]
- [[Performance Web Vitals]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\config\plugins\vibes-plug\skills\geospatial-maps-expert\SKILL.md`
