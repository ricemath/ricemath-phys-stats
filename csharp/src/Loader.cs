using System.Reflection;
using System.Runtime.InteropServices;

namespace RiceMath.PhysStats;

internal static class Loader
{
    private static readonly object Gate = new();
    private static bool installed;

    internal const string Variable = "RICEMATH_PHYS_STATS_LIB";

    internal static string FileName =>
        RuntimeInformation.IsOSPlatform(OSPlatform.Windows) ? "ricemath_phys_stats_capi.dll" :
        RuntimeInformation.IsOSPlatform(OSPlatform.OSX) ? "libricemath_phys_stats_capi.dylib" :
        "libricemath_phys_stats_capi.so";

    internal static void Install()
    {
        lock (Gate)
        {
            if (!installed)
            {
                NativeLibrary.SetDllImportResolver(typeof(Loader).Assembly, Resolve);
                installed = true;
            }
        }
    }

    internal static IntPtr Resolve(string name, Assembly assembly, DllImportSearchPath? path)
    {
        if (name != Native.Lib)
        {
            return IntPtr.Zero;
        }

        string? file = Environment.GetEnvironmentVariable(Variable);
        if (!string.IsNullOrEmpty(file))
        {
            if (NativeLibrary.TryLoad(file, out IntPtr handle))
            {
                return handle;
            }

            throw Missing($"the file named by {Variable} cannot be loaded: {file}");
        }

        string os = RuntimeInformation.IsOSPlatform(OSPlatform.Windows) ? "win" :
            RuntimeInformation.IsOSPlatform(OSPlatform.OSX) ? "osx" : "linux";
        string arch = RuntimeInformation.ProcessArchitecture.ToString().ToLowerInvariant();
        string packaged = Path.Combine(AppContext.BaseDirectory, "runtimes", $"{os}-{arch}", "native", FileName);
        if (File.Exists(packaged) && NativeLibrary.TryLoad(packaged, out IntPtr own))
        {
            return own;
        }

        if (NativeLibrary.TryLoad(FileName, assembly, path, out IntPtr system))
        {
            return system;
        }

        throw Missing("no packaged library and no library on the system search path");
    }

    private static DllNotFoundException Missing(string why) =>
        new($"Cannot load the native library {FileName}: {why}. Set the environment variable {Variable} to the full path of {FileName}.");
}
