---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (vibes-plug/angular-expert)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/software-engineering
---

# Angular Expert

## Гол санаа
Angular 22+ нь enterprise түвшний вэб програм хөгжүүлэлтийг `NgModule`-гүй **Standalone Components**, нарийн ширхэгтэй **Zoneless Signals** реактив систем, **NgRx SignalStore** төлөвийн удирдлага болон **Vitest** тестийн орчинд суурилан стандартчилдаг. Энэхүү архитектур нь хуучин Zone.js болон хүнд RxJS бүтэцтэй харьцуулахад өөрчлөлт илрүүлэлтийг (change detection) илүү хурдан, урьдчилан таамаглахуйц болгож, LCP, INP, CLS зэрэг вэб гүйцэтгэлийн хэмжүүрийг сайжруулдаг. Иймд орчин үеийн Angular төслийг анхнаас нь зөв суурилуулах, эсвэл хуучин кодыг сэргээн засварлахад эдгээр хатуу дүрэм, хэв маягийг мөрдөх нь чухал юм.

## Дэлгэрэнгүй

### 1. Төсөл үүсгэх ба шинэчлэх стандарт CLI
Шинэ Angular төслийг заавал хамгийн сүүлийн хувилбараар, Standalone, SSR болон Zoneless Signals суурьтай эхлүүлнэ:

```bash
npx @angular/cli@latest new my-angular-app --standalone --style=css --ssr
# Одоо байгаа төслийг шинэчлэх:
npx @angular/cli@latest update @angular/core @angular/cli
```

### 2. Гол архитектур ба орчин үеийн хэв маяг (Patterns)
- **Standalone Component + Signal Inputs/Outputs**: Хуучин `@Input()`, `@Output()` декораторуудын оронд `input()`, `input.required()`, `output()`, мөн тооцоолсон төлөвт `computed()` ашиглана. Компонент бүр `standalone: true` болон `ChangeDetectionStrategy.OnPush` тохиргоотой байна:

```typescript
import { Component, computed, input, output, ChangeDetectionStrategy } from '@angular/core';
import { CommonModule } from '@angular/common';

export interface UserItem {
  id: string;
  name: string;
  role: 'admin' | 'member';
}

@Component({
  selector: 'app-user-card',
  standalone: true,
  imports: [CommonModule],
  template: `
    <div class="user-card" [class.admin]="isAdmin()">
      <h3>{{ user().name }}</h3>
      <p>Role: {{ user().role }}</p>
      <button (click)="onRoleChange()">Promote</button>
    </div>
  `,
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class UserCardComponent {
  user = input.required<UserItem>();
  roleUpdated = output<string>();
  isAdmin = computed(() => this.user().role === 'admin');

  onRoleChange() {
    this.roleUpdated.emit(this.user().id);
  }
}
```

- **NgRx SignalStore**: `signalStore`, `withState`, `withComputed`, `withMethods`, `patchState`, болон `rxMethod` ашиглан модулиар төлөв удирдана (`{ providedIn: 'root' }`).
- **Deferrable Views (`@defer`)**: Хүнд бүрэлдэхүүн хэсгүүдийг дэлгэцэд орж ирэх үед ачаалж анхны багцын хэмжээг багасгана:

```html
@defer (on viewport; prefetch on idle) {
  <app-analytics-dashboard [data]="dashboardData()" />
} @placeholder {
  <div class="skeleton-loader">Loading analytics widget...</div>
} @error {
  <p>Failed to load analytics dashboard.</p>
}
```

- **Angular Material 3 (M3) Theming**: `mat.define-theme()` ашиглан `use-system-variables: true` тохируулснаар `--mat-sys-*` семантик CSS токенууд үүсэж, `html.dark-theme` дотор `@include mat.all-component-colors($dark-theme)` хэлбэрээр гэрэлтэй болон харанхуй горимыг тусгаарлана.

### 3. Заавал мөрдөх хязгаарлалтууд (Hard Guardrails)
| Хэмжигдэхүүн | Заавал мөрдөх дүрэм (Invariant) |
| :--- | :--- |
| **Standalone Enforcement** | Бүх шинэ компонент, directive, pipe нь `standalone: true` байх ба `NgModule` үүсгэхийг хатуу хориглоно. |
| **Change Detection** | Компонент бүрд `changeDetection: ChangeDetectionStrategy.OnPush` заавал бичнэ; бүх модыг шалгах анхдагч горим хориотой. |
| **Signal Primitives** | `@Input()` / `@Output()`-ын оронд `input()`, `input.required()`, `output()` ашиглана. |
| **Effect Invariant** | `effect()`-ийг хоёр талын төлөв синк хийх эсвэл өөр signal руу бичихэд ашиглахгүй; уламжлагдсан төлөвт зөвхөн `computed()` хэрэглэнэ. |
| **Гүйцэтгэл ба UI чанар** | `LCP < 1.8s`, `INP < 100ms`, `CLS < 0.05`, 1px тод хүрээ, `tabular-nums`, 5 төлөвт интерактив гэрээ, placeholder-гүй 100% бүрэн код. |

## Практикт хэрэглэх нь
- **Хэзээ ашиглах вэ**: Enterprise түвшний шинэ Angular 22+ програм босгох, хуучин `NgModule` болон хүнд RxJS дээр суурилсан Angular кодыг Standalone + Signals руу шилжүүлэх, NgRx SignalStore-оор төлөв удирдах, эсвэл `@defer` болон SSR Event Replay hydration тохируулах үед ашиглана.
- **Хэрэгжүүлэх дараалал**:
  1. `npx @angular/cli@latest new` ашиглан Standalone + SSR бүтцээр эхлүүлэх.
  2. Бүх компонентыг `OnPush` болон Signal `input()`/`output()` дээр бичих.
  3. Глобал болон дэд домэйны төлөвийг `signalStore` ашиглан тусгаарлах, SSR болон M3 систем токен (`--mat-sys-*`)-оор загварчлах.
  4. Эцсийн UI болон кодыг `visual-ui-auditor` болон `anti-slop` шалгалтаар баталгаажуулах.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/Software Engineering]]
- [[API Design Expert]]
- [[Anti-Slop Craftsmanship & 40 UI-Code Rules]]
- [[TypeScript]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\config\plugins\vibes-plug\skills\angular-expert\SKILL.md`
