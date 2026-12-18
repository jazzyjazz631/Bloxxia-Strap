using System;
using System.Diagnostics;
using System.IO;
using System.Linq;
using System.Text.Json;
using System.Text.Json.Nodes;
using System.Threading.Tasks;
using Microsoft.Win32;
using System.Windows;

namespace BloxxiaStrap.UI;

public partial class MainWindow : Window
{
    private readonly string _configPath;
    private JsonObject _config = new();
    private static readonly JsonSerializerOptions JsonOptions = new() { WriteIndented = true };

    public MainWindow()
    {
        InitializeComponent();
        var args = Environment.GetCommandLineArgs().Skip(1).ToArray();
        var statusArg = Array.IndexOf(args, "--status");
        if (statusArg >= 0 && statusArg + 1 < args.Length) StatusText.Text = args[statusArg + 1];
        var configArg = Array.IndexOf(args, "--config");
        _configPath = configArg >= 0 && configArg + 1 < args.Length
            ? Path.GetFullPath(args[configArg + 1])
            : Path.Combine(AppContext.BaseDirectory, "config.json");
        YearBox.ItemsSource = Enumerable.Range(2018, 7).Select(x => x.ToString()).ToArray();
        ThemeBox.SelectedValuePath = "Tag";
        try { LoadConfig(); }
        catch (Exception ex) { StatusText.Text = "Could not read settings: " + ex.Message; }
    }

    private void LoadConfig()
    {
        if (File.Exists(_configPath))
            _config = JsonNode.Parse(File.ReadAllText(_configPath)) as JsonObject ?? throw new InvalidDataException("config.json must contain a JSON object.");
        else
        {
            _config = new JsonObject
            {
                ["schema_version"] = 1, ["protocol"] = "bloxxiaclient",
                ["client_year"] = 2024, ["client_exe"] = DetectPlayer() ?? "C:\\Path\\To\\BloxxiaPlayerBeta.exe",
                ["launcher_exe"] = DetectLauncher(),
                ["custom_cursor"] = true, ["theme"] = "light", ["previous_registry_command"] = null,
                ["previous_registry_protocol"] = null, ["mods_dir"] = "mods",
                ["backup_mods"] = true, ["log_enabled"] = true,
                ["extra_args"] = new JsonArray()
            };
        }
        YearBox.SelectedItem = GetInt("client_year", 2024).ToString();
        LauncherPath.Text = ResolveForDisplay(GetString("launcher_exe", ""));
        ClientPath.Text = ResolveForDisplay(GetString("client_exe", ""));
        CursorBox.IsChecked = GetBool("custom_cursor", true);
        BackupBox.IsChecked = GetBool("backup_mods", true);
        ApplyCursorPreference();
        ModsPath.Text = GetString("mods_dir", "mods");
        ProtocolBox.Text = GetString("protocol", "bloxxiaclient");
        ThemeBox.SelectedValue = GetString("theme", "light");
        ApplyTheme(GetString("theme", "light"));
        RefreshModsCount();
        RefreshProtocolStatus();
    }

    private string GetString(string key, string fallback) => _config[key] is JsonValue v && v.TryGetValue<string>(out var s) ? s ?? fallback : fallback;
    private int GetInt(string key, int fallback) => _config[key] is JsonValue v && v.TryGetValue<int>(out var n) ? n : fallback;
    private bool GetBool(string key, bool fallback) => _config[key] is JsonValue v && v.TryGetValue<bool>(out var b) ? b : fallback;
    private string ResolveForDisplay(string value) => string.IsNullOrWhiteSpace(value) || Path.IsPathRooted(value) ? value : Path.GetFullPath(Path.Combine(Path.GetDirectoryName(_configPath)!, value));

    private bool SaveConfig()
    {
        try
        {
            if (!int.TryParse(YearBox.SelectedItem?.ToString(), out var year) || year is < 2018 or > 2024) throw new InvalidDataException("Choose a release from 2018 through 2024.");
            var protocol = ProtocolBox.Text.Trim();
            if (protocol.Length == 0 || protocol.Any(c => !(char.IsAsciiLetterOrDigit(c) || c is '+' or '-' or '.'))) throw new InvalidDataException("Protocol may contain ASCII letters, numbers, +, - and . only.");
            if (string.IsNullOrWhiteSpace(ClientPath.Text)) throw new InvalidDataException("Player executable path cannot be empty.");
            _config["schema_version"] = 1; _config["client_year"] = year; _config["protocol"] = protocol;
            _config["client_exe"] = ToConfigPath(ClientPath.Text.Trim());
            _config["launcher_exe"] = string.IsNullOrWhiteSpace(LauncherPath.Text) ? null : ToConfigPath(LauncherPath.Text.Trim());
            _config["custom_cursor"] = CursorBox.IsChecked == true;
            _config["backup_mods"] = BackupBox.IsChecked == true;
            _config["theme"] = ThemeBox.SelectedValue?.ToString() ?? "light";
            _config["mods_dir"] = string.IsNullOrWhiteSpace(ModsPath.Text) ? "mods" : ToConfigPath(ModsPath.Text.Trim());
            Directory.CreateDirectory(Path.GetDirectoryName(_configPath)!);
            var temp = _configPath + ".tmp";
            File.WriteAllText(temp, _config.ToJsonString(JsonOptions));
            if (File.Exists(_configPath)) File.Replace(temp, _configPath, null); else File.Move(temp, _configPath);
            StatusText.Text = "Settings saved";
            RefreshModsCount();
            return true;
        }
        catch (Exception ex) { StatusText.Text = ex.Message; return false; }
    }
    private void Save_Click(object sender, RoutedEventArgs e) => SaveConfig();

    private string ToConfigPath(string value)
    {
        var full = Path.GetFullPath(value);
        var baseDir = Path.GetDirectoryName(_configPath)!;
        var relative = Path.GetRelativePath(baseDir, full);
        return relative.Length < full.Length ? relative : full;
    }

    private void CursorBox_Changed(object sender, RoutedEventArgs e) => ApplyCursorPreference();
    private void ThemeBox_Changed(object sender, System.Windows.Controls.SelectionChangedEventArgs e)
    {
        if (ThemeBox?.SelectedValue is string theme) ApplyTheme(theme);
    }
    private void ApplyTheme(string theme)
    {
        if (theme == "system")
        {
            try
            {
                using var key = Registry.CurrentUser.OpenSubKey(@"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize");
                theme = Convert.ToInt32(key?.GetValue("AppsUseLightTheme") ?? 1) == 0 ? "dark" : "light";
            }
            catch { theme = "light"; }
        }
        var (window, card, text, secondary, border, accent) = theme switch
        {
            "dark" => ("#1C1C1E", "#2C2C2E", "#F5F5F7", "#98989D", "#3A3A3C", "#0A84FF"),
            "classic" => ("#FFFFFF", "#FFFFFF", "#111111", "#444444", "#111111", "#111111"),
            _ => ("#F5F5F7", "#FFFFFF", "#1D1D1F", "#6E6E73", "#D2D2D7", "#0071E3")
        };
        SetBrush("WindowBg", window); SetBrush("CardBg", card); SetBrush("PrimaryText", text);
        SetBrush("SecondaryText", secondary); SetBrush("Hairline", border); SetBrush("Accent", accent);
    }
    private static void SetBrush(string key, string color)
    {
        var parsed = System.Windows.Media.ColorConverter.ConvertFromString(color);
        if (Application.Current is { } app && parsed is System.Windows.Media.Color value)
            app.Resources[key] = new System.Windows.Media.SolidColorBrush(value);
    }
    private void ApplyCursorPreference()
    {
        if (CursorBox is null) return;
        var cursor = CursorBox.IsChecked == true ? System.Windows.Input.Cursors.Hand : System.Windows.Input.Cursors.Arrow;
        foreach (var button in FindVisualChildren<System.Windows.Controls.Button>(this)) button.Cursor = cursor;
    }
    private static IEnumerable<T> FindVisualChildren<T>(DependencyObject parent) where T : DependencyObject
    {
        for (var i = 0; i < System.Windows.Media.VisualTreeHelper.GetChildrenCount(parent); i++)
        {
            var child = System.Windows.Media.VisualTreeHelper.GetChild(parent, i);
            if (child is T typed) yield return typed;
            foreach (var nested in FindVisualChildren<T>(child)) yield return nested;
        }
    }

    private static OpenFileDialog ExecutablePicker(string title) => new() { Title = title, Filter = "Windows executable (*.exe)|*.exe|All files (*.*)|*.*", CheckFileExists = true };
    private void BrowseLauncher_Click(object sender, RoutedEventArgs e) { var d = ExecutablePicker("Select Bloxxia.exe or BloxxiaLauncher.exe"); d.FileName = "Bloxxia.exe"; if (d.ShowDialog(this) == true) LauncherPath.Text = d.FileName; }
    private void BrowseClient_Click(object sender, RoutedEventArgs e) { var d = ExecutablePicker("Select the Bloxxia player executable"); if (d.ShowDialog(this) == true) ClientPath.Text = d.FileName; }

    private static string[] CandidateRoots() => new[] { Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData), Environment.GetFolderPath(Environment.SpecialFolder.ApplicationData), Environment.GetFolderPath(Environment.SpecialFolder.ProgramFiles), Environment.GetFolderPath(Environment.SpecialFolder.ProgramFilesX86), Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.UserProfile), "AppData", "Local") }.Where(x => !string.IsNullOrWhiteSpace(x)).Distinct(StringComparer.OrdinalIgnoreCase).ToArray();
    private static IEnumerable<string> KnownInstallRoots() => CandidateRoots().SelectMany(root => new[] { Path.Combine(root, "Bloxxia"), Path.Combine(root, "BloxxiaLauncher"), Path.Combine(root, "Bloxxia Revival"), Path.Combine(root, "Programs", "Bloxxia") }).Distinct(StringComparer.OrdinalIgnoreCase);
    private static string? FindExecutable(IEnumerable<string> roots, params string[] names)
    {
        foreach (var name in names)
        foreach (var root in roots)
        {
            if (!Directory.Exists(root)) continue;
            var pending = new Stack<(string Path, int Depth)>(); pending.Push((root, 0));
            while (pending.Count > 0)
            {
                var (directory, depth) = pending.Pop();
                try
                {
                    var exact = Path.Combine(directory, name);
                    if (File.Exists(exact)) return exact;
                    if (depth >= 5) continue;
                    foreach (var child in Directory.EnumerateDirectories(directory))
                    {
                        try { if ((File.GetAttributes(child) & FileAttributes.ReparsePoint) == 0) pending.Push((child, depth + 1)); }
                        catch (IOException) { }
                        catch (UnauthorizedAccessException) { }
                    }
                }
                catch (IOException) { }
                catch (UnauthorizedAccessException) { }
            }
        }
        return null;
    }
    private static string? DetectLauncher() => FindExecutable(KnownInstallRoots(), "Bloxxia.exe", "BloxxiaLauncher.exe");
    private static string? DetectPlayer() => FindExecutable(KnownInstallRoots(), "BloxxiaPlayerBeta.exe", "BloxxiaPlayer2024.exe", "BloxxiaPlayer2023.exe", "BloxxiaPlayer2022.exe", "RobloxPlayerBeta.exe");
    private void Detect_Click(object sender, RoutedEventArgs e)
    {
        var launcher = DetectLauncher();
        if (launcher != null) LauncherPath.Text = launcher;
        var player = DetectPlayer();
        if (player != null) ClientPath.Text = player;
        StatusText.Text = launcher == null && player == null ? "No known install found. Choose the files manually." : "Detected available Bloxxia files";
    }

    private string CorePath => Path.Combine(AppContext.BaseDirectory, "bloxxia-strap.exe");
    private string ResolveModsDirectory()
    {
        var value = ModsPath.Text.Trim();
        return Path.IsPathRooted(value) ? value : Path.GetFullPath(Path.Combine(Path.GetDirectoryName(_configPath)!, string.IsNullOrWhiteSpace(value) ? "mods" : value));
    }
    private void RefreshModsCount()
    {
        if (ModsCountText is null) return;
        try { var count = CountModFiles(ResolveModsDirectory()); ModsCountText.Text = $"{count} mod file{(count == 1 ? "" : "s")}"; }
        catch { ModsCountText.Text = "Mod folder cannot be read"; }
    }
    private static int CountModFiles(string root)
    {
        if (!Directory.Exists(root)) return 0;
        var total = 0; var pending = new Stack<(string Path, int Depth)>(); pending.Push((root, 0));
        while (pending.Count > 0)
        {
            var (directory, depth) = pending.Pop();
            if (depth > 32) continue;
            foreach (var file in Directory.EnumerateFiles(directory))
            {
                try { if ((File.GetAttributes(file) & FileAttributes.ReparsePoint) == 0) total++; }
                catch (IOException) { }
                catch (UnauthorizedAccessException) { }
            }
            foreach (var child in Directory.EnumerateDirectories(directory))
            {
                try { if ((File.GetAttributes(child) & FileAttributes.ReparsePoint) == 0) pending.Push((child, depth + 1)); }
                catch (IOException) { }
                catch (UnauthorizedAccessException) { }
            }
        }
        return total;
    }
    private void ModsPath_Changed(object sender, System.Windows.Controls.TextChangedEventArgs e) => RefreshModsCount();
    private void OpenMods_Click(object sender, RoutedEventArgs e)
    {
        try { var dir = ResolveModsDirectory(); Directory.CreateDirectory(dir); var start = new ProcessStartInfo("explorer.exe") { UseShellExecute = false }; start.ArgumentList.Add(dir); Process.Start(start); }
        catch (Exception ex) { StatusText.Text = "Could not open mods folder: " + ex.Message; }
    }
    private void RefreshProtocolStatus()
    {
        if (ProtocolStatusText is null || ProtocolBox is null) return;
        var protocol = ProtocolBox.Text.Trim();
        if (protocol.Length == 0) { ProtocolStatusText.Text = "Enter a protocol name to check registration"; return; }
        try
        {
            using var key = Registry.CurrentUser.OpenSubKey($@"Software\Classes\{protocol}\shell\open\command");
            var current = key?.GetValue(null) as string;
            var expected = $"\"{CorePath}\" \"%1\"";
            ProtocolStatusText.Text = current == null ? "Not registered for this user" : string.Equals(current, expected, StringComparison.OrdinalIgnoreCase) ? "Registered to Bloxxia Strap for this user" : "Another app currently handles this protocol";
        }
        catch (Exception ex) { ProtocolStatusText.Text = "Could not read registration: " + ex.Message; }
    }
    private void ProtocolBox_Changed(object sender, System.Windows.Controls.TextChangedEventArgs e) => RefreshProtocolStatus();
    private async void RunCore(string verb)
    {
        try
        {
            if (!SaveConfig()) return;
            if (!File.Exists(CorePath)) throw new FileNotFoundException("Core executable is missing beside the settings app.", CorePath);
            var psi = new ProcessStartInfo(CorePath) { UseShellExecute = false, CreateNoWindow = true };
            psi.ArgumentList.Add("--config"); psi.ArgumentList.Add(_configPath); psi.ArgumentList.Add(verb);
            using var process = Process.Start(psi) ?? throw new InvalidOperationException("Could not start the core app.");
            await process.WaitForExitAsync();
            StatusText.Text = process.ExitCode == 0 ? (verb == "--register" ? "Protocol registered for this user" : "Protocol unregistered") : $"Core command failed with exit code {process.ExitCode}";
            RefreshProtocolStatus();
        }
        catch (Exception ex) { StatusText.Text = ex.Message; }
    }
    private void Register_Click(object sender, RoutedEventArgs e) => RunCore("--register");
    private void Unregister_Click(object sender, RoutedEventArgs e) => RunCore("--unregister");
    private async void DryRun_Click(object sender, RoutedEventArgs e)
    {
        if (!SaveConfig()) return;
        var uri = DryRunUriBox.Text.Trim();
        if (uri.Length == 0) { MessageBox.Show(this, "Paste a Bloxxia protocol link first.", "Dry-run link", MessageBoxButton.OK, MessageBoxImage.Information); return; }
        try
        {
            if (!File.Exists(CorePath)) throw new FileNotFoundException("Core executable is missing beside the settings app.", CorePath);
            var psi = new ProcessStartInfo(CorePath) { UseShellExecute = false, CreateNoWindow = true, RedirectStandardOutput = true, RedirectStandardError = true };
            psi.ArgumentList.Add("--config"); psi.ArgumentList.Add(_configPath); psi.ArgumentList.Add("--dry-run"); psi.ArgumentList.Add(uri);
            using var process = Process.Start(psi) ?? throw new InvalidOperationException("Could not start the dry-run.");
            var stdout = process.StandardOutput.ReadToEndAsync(); var stderr = process.StandardError.ReadToEndAsync();
            await process.WaitForExitAsync();
            var output = process.ExitCode == 0 ? await stdout : await stderr;
            MessageBox.Show(this, string.IsNullOrWhiteSpace(output) ? $"Dry-run failed with exit code {process.ExitCode}." : output.Trim(), "Bloxxia Strap dry-run", MessageBoxButton.OK, process.ExitCode == 0 ? MessageBoxImage.Information : MessageBoxImage.Error);
        }
        catch (Exception ex) { MessageBox.Show(this, ex.Message, "Could not run dry-run", MessageBoxButton.OK, MessageBoxImage.Error); }
    }
    private void OpenLog_Click(object sender, RoutedEventArgs e)
    {
        var path = Path.Combine(AppContext.BaseDirectory, "bloxxia-strap.log");
        if (!File.Exists(path)) { MessageBox.Show(this, "No log file has been created yet.", "Bloxxia Strap log", MessageBoxButton.OK, MessageBoxImage.Information); return; }
        try { var psi = new ProcessStartInfo("notepad.exe") { UseShellExecute = false }; psi.ArgumentList.Add(path); Process.Start(psi); }
        catch (Exception ex) { StatusText.Text = "Could not open log: " + ex.Message; }
    }
    private async void RestoreMods_Click(object sender, RoutedEventArgs e)
    {
        if (!SaveConfig()) return;
        try
        {
            if (!File.Exists(CorePath)) throw new FileNotFoundException("Core executable is missing beside the settings app.", CorePath);
            var psi = new ProcessStartInfo(CorePath) { UseShellExecute = false, CreateNoWindow = true };
            psi.ArgumentList.Add("--config"); psi.ArgumentList.Add(_configPath); psi.ArgumentList.Add("--restore-mods");
            using var process = Process.Start(psi) ?? throw new InvalidOperationException("Could not start the core app.");
            await process.WaitForExitAsync();
            StatusText.Text = process.ExitCode == 0 ? "Overlay backups restored" : $"Restore failed with exit code {process.ExitCode}";
        }
        catch (Exception ex) { StatusText.Text = ex.Message; }
    }
    private async void Open_Click(object sender, RoutedEventArgs e)
    {
        if (!SaveConfig()) return;
        if (!File.Exists(CorePath)) { StatusText.Text = "Core executable is missing beside the settings app."; return; }
        try
        {
            var psi = new ProcessStartInfo(CorePath) { UseShellExecute = false };
            psi.ArgumentList.Add("--config"); psi.ArgumentList.Add(_configPath); psi.ArgumentList.Add("--open");
            using var process = Process.Start(psi) ?? throw new InvalidOperationException("Could not start Bloxxia Strap.");
            await process.WaitForExitAsync();
            if (process.ExitCode != 0) StatusText.Text = $"Could not open Bloxxia (exit code {process.ExitCode})";
        }
        catch (Exception ex) { StatusText.Text = ex.Message; }
    }
}
