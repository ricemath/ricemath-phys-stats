! Replays the fixture rows of the repository through every function, both precisions,
! then checks that rejected input gives a status and leaves the output alone.
! Run from fortran/: the fixtures are in ../tests/fixtures.
program replay
  use, intrinsic :: ieee_arithmetic, only: ieee_value, ieee_quiet_nan
  use ricemath_physstats
  implicit none
  real(c_double), parameter :: eps64 = 2.0_c_double**(-52), eps32 = 2.0_c_double**(-23)
  integer, parameter :: sentinel = -17
  integer :: failures

  failures = 0
  call replay_file('../tests/fixtures/cases.tsv', '64', eps64)
  call replay_file('../tests/fixtures/cases_f32.tsv', '32', eps32)
  call check_rejections()
  if (failures > 0) then
    print '(i0, a)', failures, ' failures'
    error stop 1
  end if
  print '(a)', 'all Fortran tests passed'

contains

  subroutine expect(ok, what)
    logical, intent(in) :: ok
    character(len=*), intent(in) :: what
    if (ok) return
    failures = failures + 1
    if (failures <= 20) print '(2a)', 'FAIL: ', what
  end subroutine expect

  ! Split text at each separator into parts; n is the number of parts.
  subroutine split(text, separator, parts, n)
    character(len=*), intent(in) :: text
    character, intent(in) :: separator
    character(len=*), intent(out) :: parts(:)
    integer, intent(out) :: n
    integer :: start, i
    parts = ''
    n = 0
    start = 1
    do i = 1, len_trim(text) + 1
      if (i <= len_trim(text)) then
        if (text(i:i) /= separator) cycle
      end if
      n = n + 1
      if (n <= size(parts)) parts(n) = text(start:i - 1)
      start = i + 1
    end do
  end subroutine split

  subroutine call_function(key, args, code, values, nvalues, detail)
    character(len=*), intent(in) :: key, args(:)
    integer(c_int32_t), intent(out) :: code
    real(c_double), intent(out) :: values(5)
    integer, intent(out) :: nvalues
    type(physstats_detail), intent(inout) :: detail
    code = -1
    values = 0
    include 'dispatch.inc'
  end subroutine call_function

  subroutine replay_file(path, bits, eps)
    character(len=*), intent(in) :: path, bits
    real(c_double), intent(in) :: eps
    character(len=1024) :: line
    character(len=128) :: fields(12), args(8)
    type(physstats_detail) :: detail
    real(c_double) :: values(5), want, scale, k
    integer(c_int32_t) :: code
    integer :: unit, status, n, nargs, nvalues, index, rows
    logical :: header

    rows = 0
    header = .true.
    open (newunit=unit, file=path, status='old', action='read')
    do
      read (unit, '(a)', iostat=status) line
      if (status /= 0) exit
      if (line(1:1) == '#') cycle
      if (header) then
        header = .false.
        cycle
      end if
      call split(line, achar(9), fields, n)
      call split(fields(3), ',', args, nargs)
      call call_function(trim(fields(1)) // ':' // bits, args, code, values, nvalues, detail)
      rows = rows + 1
      associate (what => path // ': ' // trim(fields(1)) // '(' // trim(fields(3)) // ')')
        if (nvalues == 0) then
          call expect(.false., what // ' has no binding')
        else if (fields(5) == '-') then
          read (fields(4), *) index
          read (fields(6), *) want
          read (fields(7), *) scale
          read (fields(8), *) k
          call expect(code == PHYSSTATS_OK, what // ' returned an error')
          call expect(values(index + 1) == want .or. &
                      abs(values(index + 1) - want) <= k * eps * scale, what // ' differs')
        else
          call expect(all(values(1:nvalues) == sentinel), what // ' changed the output')
          if (fields(5) == 'NoValue') then
            call expect(code == PHYSSTATS_NO_VALUE, what // ' wanted NO_VALUE')
          else
            call expect(physstats_error_kind(code) == PHYSSTATS_INVALID_INPUT, &
                        what // ' wanted INVALID_INPUT')
            call expect('InvalidInput:' // physstats_text(detail%field) == trim(fields(5)), &
                        what // ' names another argument')
          end if
        end if
      end associate
    end do
    close (unit)
    call expect(rows > 0, path // ': no row was replayed')
    print '(2a, i0, a)', path, ': replayed ', rows, ' rows'
  end subroutine replay_file

  subroutine check_rejections()
    type(physstats_detail) :: detail
    real(c_double) :: out
    real(c_float) :: single
    integer(c_int32_t) :: code, count, region(2)

    out = sentinel
    code = physstats_normal_sf(ieee_value(out, ieee_quiet_nan), out, detail)
    call expect(physstats_error_kind(code) == PHYSSTATS_INVALID_INPUT, 'NaN is rejected')
    call expect(physstats_text(detail%field) == 'z' .and. out == sentinel, 'NaN detail')
    call expect(physstats_error_kind_name(code) == 'INVALID_INPUT', 'kind name')
    ! Without the optional detail.
    code = physstats_normal_sf(ieee_value(out, ieee_quiet_nan), out)
    call expect(code /= PHYSSTATS_OK, 'rejection without detail')
    code = physstats_li_ma_z(10, -1, 1.0_c_double, out, detail)
    call expect(code == PHYSSTATS_INVALID_INPUT + 512 .and. out == sentinel, 'negative count')
    call expect(physstats_text(detail%field) == 'n_off', 'negative count field')
    single = sentinel
    code = physstats_poisson_pmf(-1, 1.0_c_float, single, detail)
    call expect(physstats_error_kind(code) == PHYSSTATS_INVALID_INPUT, 'negative count f32')
    count = sentinel
    code = physstats_discovery_count(-1.0_c_double, 5.0_c_double, count, detail)
    call expect(code /= PHYSSTATS_OK .and. count == sentinel, 'count output is preserved')
    region = sentinel
    code = physstats_fc_acceptance(-1.0_c_double, 1.0_c_double, 0.9_c_double, region)
    call expect(code /= PHYSSTATS_OK .and. all(region == sentinel), 'region is preserved')
    call expect(len(physstats_version()) > 0, 'version')
  end subroutine check_rejections

end program replay
