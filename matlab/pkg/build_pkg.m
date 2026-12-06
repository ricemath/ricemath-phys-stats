function archive = build_pkg(out_dir, mex_file)
    % Build an Octave binary package outside the checkout; return its tarball path.
    % The supplied MEX must be compiled for the installing Octave and platform.
    % Copyright (c) 2026 Kevin J. Rice
    root = fileparts(fileparts(fileparts(mfilename('fullpath'))));
    if ~isfile(mex_file)
        error('ricemath:physstats:package', 'MEX file does not exist');
    end
    check_output(root, out_dir);
    if ~isfolder(out_dir)
        mkdir(out_dir);
    end
    out_dir = canonicalize_file_name(out_dir);
    description = fileread(fullfile(root, 'matlab', 'pkg', 'DESCRIPTION'));
    version = regexp(description, '(?m)^Version: (\S+)', 'tokens', 'once');
    cargo = regexp(fileread(fullfile(root, 'Cargo.toml')), ...
                   'version = "([^"]+)"', 'tokens', 'once');
    assert(strcmp(version{1}, cargo{1}), 'Package version differs from Cargo.toml');
    stage = tempname(out_dir);
    mkdir(stage);
    cleanup = onCleanup(@() rmdir(stage, 's'));
    name = ['ricemath-physstats-', version{1}];
    package = fullfile(stage, name);
    mkdir(package);
    inst = fullfile(package, 'inst');
    mkdir(inst);
    copyfile(fullfile(root, 'matlab', 'src'), fullfile(package, 'src'));
    copyfile(fullfile(root, 'matlab', 'src', '*.m'), inst);
    copyfile(fullfile(root, 'matlab', 'generated', '+ricemath'), ...
             fullfile(inst, '+ricemath'));
    copyfile(mex_file, fullfile(inst, ['ricemath_physstats_mex.', mexext()]));
    copyfile(fullfile(root, 'matlab', 'pkg', 'DESCRIPTION'), package);
    copyfile(fullfile(root, 'LICENSE-MIT'), fullfile(package, 'COPYING'));
    copyfile(fullfile(root, 'LICENSE-MIT'), package);
    copyfile(fullfile(root, 'LICENSE-APACHE'), package);
    write_index(root, package);
    archive = fullfile(out_dir, [name, '.tar.gz']);
    command = ['tar -czf ', shell_quote(archive), ' -C ', shell_quote(stage), ...
               ' ', shell_quote(name)];
    [status, message] = system(command);
    assert(status, 0, message);
end

function write_index(root, package)
    % Derive the package index from the same export list as the generated wrappers.
    % Copyright (c) 2026 Kevin J. Rice
    generator = fullfile(root, 'tools', 'matlab', 'gen_mex.py');
    [status, listed] = system(['python3 -I ', shell_quote(generator), ' --list']);
    assert(status, 0, 'Cannot list the public API');
    file = fopen(fullfile(package, 'INDEX'), 'w');
    assert(file >= 0, 'Cannot write package INDEX');
    cleanup = onCleanup(@() fclose(file));
    fprintf(file, 'ricemath-physstats >> Poisson counting statistics\nStatistics\n');
    names = [strsplit(strtrim(listed), '\n'), {'version'}];
    for name = names
        fprintf(file, ' ricemath.physstats.%s\n', name{1});
    end
end

function check_output(root, out_dir)
    % Reject checkout destinations before creating even their first directory.
    % Copyright (c) 2026 Kevin J. Rice
    ancestor = make_absolute_filename(out_dir);
    while ~isfolder(ancestor)
        [ancestor, leaf] = fileparts(ancestor);
        assert(~isempty(ancestor) && ~strcmp(leaf, '..'), 'Invalid output directory');
    end
    ancestor = canonicalize_file_name(ancestor);
    tree = canonicalize_file_name(root);
    if strcmp(ancestor, tree) || strncmp(ancestor, [tree, filesep], numel(tree) + 1)
        error('ricemath:physstats:package', 'Output directory must be outside the checkout');
    end
end

function value = shell_quote(value)
    % Protect literal path characters from POSIX shell expansion.
    % Copyright (c) 2026 Kevin J. Rice
    quote = char(39);
    value = [quote, strrep(value, quote, char([39, 34, 39, 34, 39])), quote];
end
