import { useEffect, useState } from "react";
import { invoke, isTauri } from "@tauri-apps/api/core";

type TelemetrySnapshot = { processes: { pid: number; name: string; executable: string | null }[]; removable_drives: string[]; note: string };
import {
  Activity, AlertTriangle, ArrowUpRight, Check, ChevronRight, CircleHelp,
  Cpu, FileSearch, HardDrive, LayoutDashboard, LockKeyhole, Monitor,
  Network, RefreshCw, ScanLine, Settings, Shield, ShieldCheck, Usb,
} from "lucide-react";

const nav = [
  { label: "Тойм", icon: LayoutDashboard },
  { label: "Файл шалгах", icon: FileSearch },
  { label: "Аюулын түүх", icon: AlertTriangle },
  { label: "Процесс", icon: Activity },
  { label: "Сүлжээ", icon: Network },
  { label: "USB хамгаалалт", icon: Usb },
  { label: "Тохиргоо", icon: Settings },
];

function App() {
  const [active, setActive] = useState("Тойм");
  const [scanning, setScanning] = useState(false);
  const [scanDone, setScanDone] = useState(false);
  const [telemetry, setTelemetry] = useState<TelemetrySnapshot | null>(null);

  useEffect(() => {
    if (!isTauri()) return;
    invoke<TelemetrySnapshot>("get_telemetry_snapshot")
      .then(setTelemetry)
      .catch(() => setTelemetry(null));
  }, []);

  const runDemoScan = () => {
    setScanning(true);
    setScanDone(false);
    window.setTimeout(() => {
      setScanning(false);
      setScanDone(true);
    }, 900);
  };

  return (
    <div className="shell">
      <aside className="sidebar">
        <div className="brand">
          <div className="brand-mark"><Shield size={23} strokeWidth={2.2} /></div>
          <div><strong>BOROSEC</strong><span>AI NANO</span></div>
        </div>
        <div className="nav-label">ҮНДСЭН ЦЭС</div>
        <nav>
          {nav.map(({ label, icon: Icon }) => (
            <button className={active === label ? "nav-item active" : "nav-item"} key={label} onClick={() => setActive(label)}>
              <Icon size={17} /><span>{label}</span>{active === label && <ChevronRight size={15} className="nav-chevron" />}
            </button>
          ))}
        </nav>
        <div className="sidebar-bottom">
          <div className="plan-card">
            <div className="plan-top"><LockKeyhole size={15}/><span>Таны эрх</span></div>
            <strong>PREVIEW</strong>
            <p>Лицензийн үйлчилгээ хараахан холбогдоогүй</p>
            <button onClick={() => setActive("Тохиргоо")}>Лицензийн мэдээлэл <ArrowUpRight size={14}/></button>
          </div>
          <div className="version"><span className="green-dot"/> Development Preview <span>v0.1.0</span></div>
        </div>
      </aside>

      <main className="main">
        <header className="topbar">
          <div><span className="crumb">BOROSEC AI NANO</span><ChevronRight size={14}/><strong>{active}</strong></div>
          <div className="top-actions"><span className="local-pill"><span className="green-dot"/> Локал горим</span><button className="icon-button" aria-label="Тусламж"><CircleHelp size={18}/></button></div>
        </header>

        <section className="content">
          <div className="welcome">
            <div><div className="eyebrow">LOCAL-FIRST ENDPOINT SECURITY</div><h1>Тавтай морил.</h1><p>Төхөөрөмжийн хамгаалалтын ерөнхий төлөв.</p></div>
            <div className="date-chip"><Monitor size={15}/> Windows төхөөрөмж</div>
          </div>

          <div className="preview-banner"><div className="preview-icon"><AlertTriangle size={18}/></div><div><strong>{telemetry ? "Tauri 2 native холболт идэвхтэй" : "Хөгжүүлэлтийн preview"}</strong><p>{telemetry ? "Процесс болон зөөврийн дискний metadata-г төхөөрөмж дээр локал уншиж байна. Энэ нь malware verdict биш бөгөөд ямар ч процесс зогсоохгүй." : "Browser preview горим. Native telemetry нь Tauri 2 desktop build дээр ажиллана."}</p></div></div>

          <div className="hero-card">
            <div className="hero-orb"><ShieldCheck size={42}/></div>
            <div className="hero-copy"><span className="status-label">ХАМГААЛАЛТЫН ТӨЛӨВ</span><h2>{telemetry ? "Native telemetry холбогдлоо" : "Үндсэн хөдөлгүүр хөгжүүлэлтэд"}</h2><p>{telemetry ? "Төхөөрөмжийн процесс болон USB metadata локал уншигдаж байна." : "Локал scanner болон event monitoring хөгжүүлэлтийн шатанд."}</p></div>
            <div className="hero-status"><span className="green-dot"/> {telemetry ? "NATIVE CONNECTED" : "DEVELOPMENT"}</div>
          </div>

          <div className="section-heading"><div><h2>Хамгаалалтын модулиуд</h2><p>Холболтын бодит төлөвийг интеграцийн дараа харуулна.</p></div><button className="text-button" onClick={() => setActive("Тохиргоо")}>Тохиргоо <ArrowUpRight size={14}/></button></div>
          <div className="module-grid">
            {[
              { name: "Файл шалгалт", desc: "SHA-256 read-only inventory", icon: FileSearch, state: "ENGINE SCAFFOLD" },
              { name: "Процессын хяналт", desc: "Local process metadata snapshot", icon: Cpu, state: telemetry ? "CONNECTED" : "PREVIEW" },
              { name: "USB хамгаалалт", desc: "Removable drive metadata", icon: Usb, state: telemetry ? "CONNECTED" : "PREVIEW" },
              { name: "Сүлжээний хяналт", desc: "Connection event monitoring", icon: Network, state: "PLANNED" },
              { name: "Файлын бүрэн бүтэн байдал", desc: "Baseline and change tracking", icon: HardDrive, state: "PLANNED" },
              { name: "AI Security Analyst", desc: "Optional on-device assistant", icon: Activity, state: "PLANNED" },
            ].map(({ name, desc, icon: Icon, state }) => <div className="module-card" key={name}><div className="module-icon"><Icon size={19}/></div><div className="module-info"><strong>{name}</strong><span>{desc}</span></div><span className="module-state">{state}</span></div>)}
          </div>

          <div className="bottom-grid">
            <div className="panel scan-panel">
              <div className="panel-title"><div><h3>Файл шалгагч</h3><p>Локал read-only SHA-256 inventory</p></div><ScanLine size={18}/></div>
              <div className="scan-empty"><div className="scan-symbol"><FileSearch size={25}/></div><strong>{scanDone ? "Demo үйлдэл дууслаа" : "Бодит скан холбогдоогүй"}</strong><span>{scanDone ? "UI demo амжилттай. Энэ үйлдэл файл шалгаагүй." : "Одоогоор энэ товч бодит файл шалгахгүй. CLI scanner-ийг дараагийн интеграцид холбоно."}</span></div>
              <button className="primary-button" disabled={scanning} onClick={runDemoScan}><RefreshCw size={15} className={scanning ? "spin" : ""}/>{scanning ? "Demo ажиллаж байна..." : "Интерфейсийн demo"}</button>
            </div>
            <div className="panel device-panel">
              <div className="panel-title"><div><h3>Төхөөрөмжийн мэдээлэл</h3><p>Native telemetry боломжтой үед локал уншина</p></div><Monitor size={18}/></div>
              <div className="device-row"><span>Үйлдлийн систем</span><strong>Windows 10 / 11</strong></div>
              <div className="device-row"><span>Горим</span><strong>Local-first</strong></div>
              <div className="device-row"><span>GPU шаардлага</span><strong>Үгүй</strong></div>
              <div className="device-row"><span>Идэвхтэй процесс</span><strong>{telemetry ? telemetry.processes.length : "—"}</strong></div>
              <div className="device-row"><span>Зөөврийн USB диск</span><strong>{telemetry ? telemetry.removable_drives.length : "—"}</strong></div>
              <div className="device-row"><span>AI модуль</span><strong>Optional / not installed</strong></div>
              <div className="device-row"><span>Лиценз</span><strong className="free-tag"><Check size={13}/> Preview</strong></div>
            </div>
          </div>
          <footer><span>© 2026 BOROSEC AI NANO</span><span>Хөнгөн. Локал. Хяналттай.</span></footer>
        </section>
      </main>
    </div>
  );
}

export default App;
