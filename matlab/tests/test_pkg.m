function test_pkg()
    % Given a built archive, an isolated install loads without checkout bindings.
    % Copyright (c) 2026 Kevin J. Rice
    root = fileparts(fileparts(fileparts(mfilename('fullpath'))));
    saved_path = path();
    restore_path = onCleanup(@() path(saved_path));
    addpath(fullfile(root, 'matlab', 'pkg'));
    folder = tempname();
    mkdir(folder);
    remove_folder = onCleanup(@() rmdir(folder, 's'));
    [prefix, arch] = pkg('prefix');
    local_list = pkg('local_list');
    global_list = pkg('global_list');
    restore_pkg = onCleanup(@() restore_settings(prefix, arch, local_list, global_list));
    pkg('prefix', fullfile(folder, 'installed'), fullfile(folder, 'arch'));
    pkg('local_list', fullfile(folder, 'local-list'));
    pkg('global_list', fullfile(folder, 'global-list'));
    mex_file = which('ricemath_physstats_mex');
    archive = build_pkg(fullfile(folder, 'build'), mex_file);
    assert(isfile(archive));
    pkg('install', '-local', archive);
    uninstall = onCleanup(@() pkg('uninstall', '-local', 'ricemath-physstats'));
    rmpath(fullfile(root, 'matlab', 'src'), fullfile(root, 'matlab', 'generated'), ...
           fileparts(mex_file));
    clear ricemath_physstats_mex ricemath_physstats_call;
    pkg('load', 'ricemath-physstats');
    assert(strncmp(which('ricemath_physstats_mex'), folder, numel(folder)));
    assert(strncmp(which('ricemath.physstats.normal_sf'), folder, numel(folder)));
    assert(ricemath.physstats.normal_sf(0), 0.5);
    assert(isa(ricemath.physstats.normal_sf(single(0)), 'single'));
    assert(ricemath.physstats.version(), '0.1.0');
    pkg('unload', 'ricemath-physstats');
end

function restore_settings(prefix, arch, local_list, global_list)
    % Restore package configuration even after a failed install or assertion.
    % Copyright (c) 2026 Kevin J. Rice
    pkg('prefix', prefix, arch);
    pkg('local_list', local_list);
    pkg('global_list', global_list);
end

%!test
%! test_pkg();
