function test_pkg(folder, archive)
    % Given a built archive, an isolated install loads without checkout bindings.
    % Copyright (c) 2026 Kevin J. Rice
    if nargin > 0
        install_package(folder, archive);
        return
    end
    root = fileparts(fileparts(fileparts(mfilename('fullpath'))));
    saved_path = path();
    restore_path = onCleanup(@() path(saved_path));
    addpath(fullfile(root, 'matlab', 'pkg'));
    folder = tempname();
    mkdir(folder);
    remove_folder = onCleanup(@() rmdir(folder, 's'));
    mex_file = which('ricemath_physstats_mex');
    forbidden = fullfile(root, 'matlab', 'pkg', 'forbidden-output');
    fail('build_pkg(forbidden, mex_file)', 'outside the checkout');
    assert(~isfolder(forbidden));
    archive = build_pkg(fullfile(folder, 'build'), mex_file);
    assert(isfile(archive));
    % A child has no checkout binding paths and cannot change this process's registry.
    names = {'RICEMATH_PKG_TESTS', 'RICEMATH_PKG_FOLDER', 'RICEMATH_PKG_ARCHIVE'};
    saved = cellfun(@getenv, names, 'UniformOutput', false);
    restore_env = onCleanup(@() restore_environment(names, saved));
    setenv(names{1}, fullfile(root, 'matlab', 'tests'));
    setenv(names{2}, folder);
    setenv(names{3}, archive);
    command = ['octave --no-gui --no-window-system --norc --quiet --eval "', ...
               'addpath(getenv(''RICEMATH_PKG_TESTS'')); ', ...
               'test_pkg(getenv(''RICEMATH_PKG_FOLDER''), ', ...
               'getenv(''RICEMATH_PKG_ARCHIVE''));"'];
    [status, output] = system(command);
    assert(status, 0, output);
end

function install_package(folder, archive)
    % Temporary local and global registries keep the user's package store untouched.
    % Copyright (c) 2026 Kevin J. Rice
    pkg('prefix', fullfile(folder, 'installed'), fullfile(folder, 'arch'));
    pkg('local_list', fullfile(folder, 'local-list'));
    pkg('global_list', fullfile(folder, 'global-list'));
    pkg('install', '-local', archive);
    uninstall = onCleanup(@() pkg('uninstall', '-local', 'ricemath-physstats'));
    pkg('load', 'ricemath-physstats');
    assert(strncmp(which('ricemath_physstats_mex'), folder, numel(folder)));
    assert(strncmp(which('ricemath.physstats.normal_sf'), folder, numel(folder)));
    assert(ricemath.physstats.normal_sf(0), 0.5);
    assert(isa(ricemath.physstats.normal_sf(single(0)), 'single'));
    root = fileparts(fileparts(fileparts(mfilename('fullpath'))));
    cargo = regexp(fileread(fullfile(root, 'Cargo.toml')), ...
                   'version = "([^"]+)"', 'tokens', 'once');
    assert(ricemath.physstats.version(), cargo{1});
    pkg('unload', 'ricemath-physstats');
end

function restore_environment(names, saved)
    % Undo temporary child-process parameters even when an assertion fails.
    % Copyright (c) 2026 Kevin J. Rice
    for index = 1:numel(names)
        setenv(names{index}, saved{index});
    end
end

%!test
%! test_pkg();
