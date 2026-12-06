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
    folder = [tempname(), ' package test'];
    mkdir(folder);
    remove_folder = onCleanup(@() rmdir(folder, 's'));
    mex_file = which('ricemath_physstats_mex');
    forbidden = fullfile(root, 'matlab', 'pkg', 'forbidden-output');
    fail('build_pkg(forbidden, mex_file)', 'outside the checkout');
    assert(~isfolder(forbidden));
    archive = build_pkg(fullfile(folder, 'build'), mex_file);
    assert(isfile(archive));
    check_archive(root, folder, archive);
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

function check_archive(root, folder, archive)
    % The archive carries its sources, every wrapper, index, metadata and licences.
    % Copyright (c) 2026 Kevin J. Rice
    destination = fullfile(folder, 'unpacked');
    mkdir(destination);
    quote = char(39);
    escape = @(value) [quote, strrep(value, quote, char([39, 34, 39, 34, 39])), quote];
    [status, message] = system(['tar -xzf ', escape(archive), ' -C ', escape(destination)]);
    assert(status, 0, message);
    packages = dir(fullfile(destination, 'ricemath-physstats-*'));
    assert(numel(packages), 1);
    package = fullfile(destination, packages(1).name);
    for name = {'LICENSE-MIT', 'LICENSE-APACHE'}
        assert(fileread(fullfile(package, name{1})), fileread(fullfile(root, name{1})));
    end
    assert(fileread(fullfile(package, 'COPYING')), fileread(fullfile(root, 'LICENSE-MIT')));
    assert(isfile(fullfile(package, 'src', 'mex_core.c')));
    assert(isfile(fullfile(package, 'inst', ['ricemath_physstats_mex.', mexext()])));
    assert(isfile(fullfile(package, 'inst', 'ricemath_physstats_call.m')));
    index = fileread(fullfile(package, 'INDEX'));
    for name = [ricemath_physstats_mex('functions')(:)', {'version'}]
        assert(~isempty(strfind(index, [' ricemath.physstats.', name{1}, sprintf('\n')])));
        assert(isfile(fullfile(package, 'inst', '+ricemath', '+physstats', [name{1}, '.m'])));
    end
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
