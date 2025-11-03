import { useTheme, Theme } from "../contexts/theme.context";

export default function ThemeToggle() {
  const { theme, setTheme } = useTheme();

  const themes: Array<{ value: Theme; label: string; icon: string }> = [
    { value: "light", label: "Light", icon: "☀️" },
    { value: "dark", label: "Dark", icon: "🌙" },
    { value: "aqua", label: "Aqua", icon: "🌊" },
  ];

  return (
    <div className="flex items-center gap-1 bg-gray-800 rounded-lg p-1">
      {themes.map((t) => (
        <button
          key={t.value}
          onClick={() => setTheme(t.value)}
          className={`px-2 py-1.5 text-xs rounded transition-all flex items-center gap-1 ${
            theme === t.value
              ? "bg-gray-700 text-white shadow-sm"
              : "text-gray-400 hover:text-white"
          }`}
          title={t.label}
        >
          <span>{t.icon}</span>
          <span className="hidden sm:inline">{t.label}</span>
        </button>
      ))}
    </div>
  );
}

