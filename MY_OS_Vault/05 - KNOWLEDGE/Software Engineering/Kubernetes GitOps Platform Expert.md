---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (vibes-plug/kubernetes-gitops-platform-expert)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/software-engineering
---

# Kubernetes GitOps Platform Expert

## Гол санаа
**Kubernetes GitOps Platform** архитектур нь дэд бүтцийн төлөвийг Git-д тунхаглан (`declarative`) хадгалж, автоматаар ижилсүүлэх замаар зөрүүгүй (`zero-drift`), өөрөө сэргэх чадвартай (`self-healing`) кластер орчныг бий болгодог. Орчин үеийн 2026 оны стандарт нь `ArgoCD` эсвэл `Flux v2` дээр суурилсан pull-based GitOps, `Kubernetes Gateway API` траффик чиглүүлэлт, `Cilium eBPF` sidecar-гүй сүлжээний аюулгүй байдал, болон `KEDA` үйл явдалд суурилсан авто-өргөтгөл зэргийг нэгтгэдэг. Ингэснээр гар ажиллагаанаас үүдэлтэй тохиргооны алдааг арилгаж, аюулгүй байдал ба найдвартай ажиллагааны (SLO) хатуу баталгааг хангадаг.

## Дэлгэрэнгүй

### 1. Cloud-Native Платформын Стек Матриц (2026)

| Давхарга | Хуучин аргачлал (Deprecated) | 2026 оны стандарт | Архитектурын давуу тал |
| :--- | :--- | :--- | :--- |
| **Deployment Sync** | CI дотроос `kubectl apply` шууд ажиллуулах | **ArgoCD ApplicationSets** (Pull-based GitOps) | Drift автоматаар засах, Git-ийн криптограф аудит мөр |
| **Ingress / Routing** | `ingress-nginx` annotation-ууд | **Kubernetes Gateway API** (`HTTPRoute` + Envoy/Cilium) | Үүрэг тусгаарлалт, native canary weight хуваарилалт |
| **Networking & mTLS** | `kube-proxy` iptables + хүнд sidecar mesh | **Cilium eBPF** (Sidecarless Service Mesh) | Kernel түвшний пакет боловсруулалт, DNS/L7 бодлого |
| **Autoscaling** | Зөвхөн CPU дээр суурилсан `HorizontalPodAutoscaler` | **KEDA** (Queue / Prometheus / GPU метрик) | Scale-to-zero ажиллуулга ба дарааллын гүнд суурилсан өсөлт |

### 2. Заавал мөрдөх хамгаалалтын дүрмүүд (Hard Guardrails)
- **Immutable Image Digest Pinning**: Контейнерийн image бүрийг өөрчлөгддөг `:latest` tag бус, хувиршгүй `@sha256:...` digest-ээр (`registry/app:1.4.2@sha256:...`) түгжих.
- **Pod Security Standards (`restricted`)**: Бүх контейнерт `runAsNonRoot: true`, `readOnlyRootFilesystem: true`, `allowPrivilegeEscalation: false`, `seccompProfile.type: RuntimeDefault`, `capabilities.drop: ["ALL"]` болон `automountServiceAccountToken: false` (API сервертэй харьцахгүй үед) тохируулах.
- **QoS Resource Requests & Limits**: Хуваарилагч болон Karpenter тогтвортой bin-packing хийх, OOM eviction-оос сэргийлэхийн тулд CPU/Memory `requests` болон `limits`-ийг тодорхой заах (чухал үйлчилгээнд `requests.memory == limits.memory` буюу `Guaranteed` түвшин).
- **Zero Plaintext Secret Manifests in Git**: `data` эсвэл `stringData` агуулсан `kind: Secret` файлыг Git-д хэзээ ч хадгалахгүй байх; Vault/Infisical/KMS-ээс External Secrets Operator (`ExternalSecret` CRD, `external-secrets.io/v1beta1`) ашиглан синк хийх.
- **Default-Deny Cilium Network Policies**: Namespace түвшинд default-deny ingress/egress хэрэгжүүлж, зөвхөн зөвшөөрөгдсөн үйлчилгээний endpoint болон гадаад FQDN (`toFQDNs`) руу гарах урсгалыг нээх.
- **Automated Metric-Gated Progressive Delivery**: Продакшн rollout-ийг Argo Rollouts `AnalysisTemplate` болон Prometheus SLO шалгуураар (`success-rate >= 0.995` буюу `error_rate < 1%`, `p99_latency < 250ms`) хянаж, алдаа гарвал автоматаар rollback хийх.

### 3. Гол тохиргооны загварууд (Canonical YAML Patterns)

**KEDA Prometheus ScaledObject & Hardened Workload:**
- `Deployment` нь `topologySpreadConstraints` (`topology.kubernetes.io/zone`, `maxSkew: 1`) болон `PodDisruptionBudget` (`minAvailable: "75%"`) ашиглаж availability zone дамнасан тэнцвэрийг хадгална.
- `KEDA` (`keda.sh/v1alpha1`, `ScaledObject`) нь Prometheus-ийн `http_server_requests_seconds_count` метрик дээр тулгуурлан `minReplicaCount: 3`-аас `maxReplicaCount: 25` хүртэл өргөтгөнө.

```yaml
apiVersion: keda.sh/v1alpha1
kind: ScaledObject
metadata:
  name: vibes-api-scaler
  namespace: production
spec:
  scaleTargetRef:
    name: vibes-api
  minReplicaCount: 3
  maxReplicaCount: 25
  cooldownPeriod: 120
  triggers:
    - type: prometheus
      metadata:
        serverAddress: http://prometheus-operated.monitoring.svc:9090
        metricName: http_requests_per_second
        threshold: "200"
        query: sum(rate(http_server_requests_seconds_count{service="vibes-api"}[1m]))
```

**Cilium Zero-Trust NetworkPolicy (`cilium.io/v2`):**
```yaml
apiVersion: cilium.io/v2
kind: CiliumNetworkPolicy
metadata:
  name: vibes-api-zero-trust
  namespace: production
spec:
  endpointSelector:
    matchLabels:
      app.kubernetes.io/name: vibes-api
  ingress:
    - fromEndpoints:
        - matchLabels:
            io.kubernetes.pod.namespace: gateway-system
      toPorts:
        - ports: [{ port: "8080", protocol: TCP }]
  egress:
    - toEndpoints:
        - matchLabels:
            app.kubernetes.io/name: postgres-pooler
      toPorts:
        - ports: [{ port: "5432", protocol: TCP }]
    - toFQDNs:
        - matchName: "api.doku.com"
      toPorts:
        - ports: [{ port: "443", protocol: TCP }]
```

**Gateway API Canary (`HTTPRoute`) ба Argo Rollouts (`AnalysisTemplate`):**
- `HTTPRoute` (`gateway.networking.k8s.io/v1`) нь `weight: 90` (primary) болон `weight: 10` (canary) байдлаар урсгалыг sidecar-гүй хуваана.
- `Rollout` (`argoproj.io/v1alpha1`) нь `setWeight: 10` → `pause: 2m` → `AnalysisTemplate (http-slo-gate)` → `setWeight: 50` → `pause: 3m` алхмаар ахиулна.

**Karpenter v1 NodePool (`karpenter.sh/v1`):**
- `consolidationPolicy: WhenEmptyOrUnderutilized` (`consolidateAfter: 60s`), `budgets: [{ nodes: "10%" }]`, `expireAfter: 720h` тохиргоогоор сул эсвэл дутуу ашиглагдсан node-уудыг нэгтгэж зардлыг бууруулна.

### 4. Продакшн шалгах хуудас (Verification Checklist)
- [ ] Бүх container image `@sha256:...` digest-ээр түгжигдсэн (`:latest` ашиглаагүй).
- [ ] API сервертэй харьцахгүй бүх pod дээр `automountServiceAccountToken: false` тохируулсан.
- [ ] Чухал үйлчилгээний санах ойн `requests == limits` (`Guaranteed` QoS) баталгаажсан.
- [ ] Нууц түлхүүрүүд Git-д ил биш, зөвхөн `ExternalSecret` CRD-ээр дамжиж ордог.
- [ ] ArgoCD `selfHeal: true`, `prune: true` болон canary `AnalysisTemplate` метрик хаалтууд идэвхтэй.

## Практикт хэрэглэх нь
- **Хэзээ ашиглах вэ:** Шинэ продакшн Kubernetes кластер босгох, хуучин `kubectl apply` / `ingress-nginx` / `kube-proxy` бүтцийг орчин үеийн GitOps стек рүү шилжүүлэх, эсвэл multi-tenant орчинд zero-trust сүлжээний тусгаарлалт ба авто-масштаб тохируулах үед ашиглана.
- **Хэрэгжүүлэх дараалал:** Эхлээд image build хэсгийг rootless distroless ба Cosign гарын үсгээр баталгаажуулж, GitOps репозиторт `ArgoCD ApplicationSets` болон `ExternalSecret` үүсгэнэ. Дараа нь `CiliumNetworkPolicy`-оор default-deny сүлжээг хааж, `Gateway API` + `Argo Rollouts` + `KEDA` + `Karpenter v1`-ийг шат дараатай нэвтрүүлнэ.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/Software Engineering]]
- [[Docker & Containerization]]
- [[Zero-Trust Secret Management]]
- [[CI-CD & GitOps Pipelines]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\config\plugins\vibes-plug\skills\kubernetes-gitops-platform-expert\SKILL.md`
