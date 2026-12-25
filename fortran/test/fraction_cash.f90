! Replays the rows of tests/data/fraction_cash.tsv through the fraction and Cash functions,
! with the tolerances of the Rust test, and checks that rejected input gives a status.
! Run from fortran/: the reference file is in ../tests/data.
program fraction_cash
  use ricemath_physstats
  implicit none
  integer :: failures, rows

  failures = 0
  rows = 0
  call replay('../tests/data/fraction_cash.tsv')
  call check_rejections()
  if (failures > 0) then
    print '(i0, a)', failures, ' failures'
    error stop 1
  end if
  print '(a, i0, a)', 'fraction and Cash tests passed, rows: ', rows

contains

  subroutine expect(ok, what)
    logical, intent(in) :: ok
    character(len=*), intent(in) :: what
    if (ok) return
    failures = failures + 1
    if (failures <= 20) print '(2a)', 'FAIL: ', what
  end subroutine expect

  function close_to(got, want, rel, floor) result(ok)
    real(c_double), intent(in) :: got, want, rel, floor
    logical :: ok
    ok = abs(got - want) <= max(floor, rel * abs(want))
  end function close_to

  ! The piece number i (from 1) of text between the separators.
  function piece(text, separator, i) result(part)
    character(len=*), intent(in) :: text
    character, intent(in) :: separator
    integer, intent(in) :: i
    character(len=:), allocatable :: part
    integer :: k, start, found
    found = 1
    start = 1
    part = ''
    do k = 1, len_trim(text) + 1
      if (k <= len_trim(text)) then
        if (text(k:k) /= separator) cycle
      end if
      if (found == i) then
        part = text(start:k - 1)
        return
      end if
      found = found + 1
      start = k + 1
    end do
  end function piece

  function count_words(text) result(n)
    character(len=*), intent(in) :: text
    integer :: n, k
    n = 0
    do k = 1, len_trim(text)
      if (text(k:k) == ' ') cycle
      if (k == 1) then
        n = n + 1
      else if (text(k - 1:k - 1) == ' ') then
        n = n + 1
      end if
    end do
  end function count_words

  function reals_of(text) result(values)
    character(len=*), intent(in) :: text
    real(c_double), allocatable :: values(:)
    allocate (values(count_words(text)))
    read (text, *) values
  end function reals_of

  function counts_of(text) result(values)
    character(len=*), intent(in) :: text
    integer(c_int32_t), allocatable :: values(:)
    allocate (values(count_words(text)))
    read (text, *) values
  end function counts_of

  subroutine replay(path)
    character(len=*), intent(in) :: path
    character(len=2048) :: line
    character(len=:), allocatable :: kind, args, want
    real(c_double), allocatable :: v(:), a(:)
    real(c_double) :: out, pair(2)
    integer(c_int32_t) :: code, k, n
    integer :: unit, status
    type(physstats_detail) :: detail

    open (newunit=unit, file=path, status='old', action='read')
    do
      read (unit, '(a)', iostat=status) line
      if (status /= 0) exit
      if (line(1:1) == '#') cycle
      kind = piece(line, achar(9), 1)
      args = piece(line, achar(9), 2)
      want = piece(line, achar(9), 3)
      v = reals_of(want)
      rows = rows + 1
      select case (kind)
      case ('beta_cdf')
        a = reals_of(replace_bars(args))
        code = physstats_beta_cdf(a(1), a(2), a(3), out, detail)
        call expect(code == PHYSSTATS_OK .and. close_to(out, v(1), 1.0e-9_c_double, 1.0e-14_c_double), &
                    'beta_cdf ' // args)
      case ('beta_quantile')
        a = reals_of(replace_bars(args))
        code = physstats_beta_quantile(a(1), a(2), a(3), out, detail)
        call expect(code == PHYSSTATS_OK .and. close_to(out, v(1), 1.0e-12_c_double, 1.0e-14_c_double), &
                    'beta_quantile ' // args)
      case ('bayes')
        a = reals_of(replace_bars(args))
        k = nint(a(1))
        n = nint(a(2))
        code = physstats_fraction_interval_bayes(k, n, a(3), a(4), a(5), pair, detail)
        call expect(code == PHYSSTATS_OK .and. close_to(pair(1), v(1), 1.0e-11_c_double, 1.0e-14_c_double) &
                    .and. close_to(pair(2), v(2), 1.0e-11_c_double, 1.0e-14_c_double), 'bayes ' // args)
      case ('median')
        a = reals_of(replace_bars(args))
        code = physstats_fraction_median_bayes(nint(a(1)), nint(a(2)), a(3), a(4), out, detail)
        call expect(code == PHYSSTATS_OK .and. close_to(out, v(1), 1.0e-11_c_double, 1.0e-14_c_double), &
                    'median ' // args)
      case ('exact', 'wilson')
        a = reals_of(replace_bars(args))
        if (kind == 'exact') then
          code = physstats_fraction_interval_exact(nint(a(1)), nint(a(2)), a(3), pair, detail)
        else
          code = physstats_fraction_interval_wilson(nint(a(1)), nint(a(2)), a(3), pair, detail)
        end if
        call expect(code == PHYSSTATS_OK .and. close_to(pair(1), v(1), 1.0e-10_c_double, 1.0e-14_c_double) &
                    .and. close_to(pair(2), v(2), 1.0e-10_c_double, 1.0e-14_c_double), kind // ' ' // args)
      case ('cash')
        code = physstats_cash(counts_of(piece(args, '|', 1)), reals_of(piece(args, '|', 2)), out, detail)
        call expect(code == PHYSSTATS_OK .and. close_to(out, v(1), 1.0e-13_c_double, 1.0e-13_c_double), 'cash')
      case ('cstat')
        code = physstats_cstat(counts_of(piece(args, '|', 1)), reals_of(piece(args, '|', 2)), out, detail)
        call expect(code == PHYSSTATS_OK .and. close_to(out, v(1), 1.0e-13_c_double, 1.0e-13_c_double), 'cstat')
      case ('cstat_expected')
        code = physstats_cstat_expected(reals_of(args), pair, detail)
        call expect(code == PHYSSTATS_OK .and. close_to(pair(1), v(1), 1.0e-9_c_double, 1.0e-12_c_double) &
                    .and. close_to(pair(2), v(2), 1.0e-9_c_double, 1.0e-12_c_double), 'cstat_expected ' // args)
      case ('wstat')
        a = reals_of(piece(args, '|', 3))
        code = physstats_wstat(counts_of(piece(args, '|', 1)), counts_of(piece(args, '|', 2)), &
                               reals_of(piece(args, '|', 4)), a(1), out, detail)
        call expect(code == PHYSSTATS_OK .and. close_to(out, v(1), 1.0e-12_c_double, 1.0e-12_c_double), 'wstat')
      case default
        call expect(.false., 'unknown kind ' // kind)
      end select
    end do
    close (unit)
    call expect(rows > 0, 'no row was replayed')
  end subroutine replay

  function replace_bars(text) result(res)
    character(len=*), intent(in) :: text
    character(len=len(text)) :: res
    integer :: i
    res = text
    do i = 1, len(text)
      if (res(i:i) == '|') res(i:i) = ' '
    end do
  end function replace_bars

  subroutine check_rejections()
    type(physstats_detail) :: detail
    real(c_double) :: out, pair(2)
    real(c_float) :: single
    integer(c_int32_t) :: code

    out = -17
    code = physstats_beta_cdf(2.0_c_double, 1.0_c_double, 1.0_c_double, out, detail)
    call expect(physstats_error_kind(code) == PHYSSTATS_INVALID_INPUT .and. out == -17, 'beta_cdf x above 1')
    call expect(physstats_text(detail%field) == 'x', 'beta_cdf field')
    pair = -17
    code = physstats_fraction_interval_wilson(5, 3, 0.9_c_double, pair, detail)
    call expect(physstats_error_kind(code) == PHYSSTATS_INVALID_INPUT .and. all(pair == -17), 'wilson k above n')
    code = physstats_fraction_interval_exact(-1, 3, 0.9_c_double, pair, detail)
    call expect(code == PHYSSTATS_INVALID_INPUT + 256, 'exact negative k')
    single = -17
    code = physstats_beta_quantile(1.5_c_float, 1.0_c_float, 1.0_c_float, single, detail)
    call expect(code /= PHYSSTATS_OK .and. single == -17, 'beta_quantile p above 1 in single precision')
    out = -17
    code = physstats_cash([1, 2], [1.0_c_double], out, detail)
    call expect(physstats_error_kind(code) == PHYSSTATS_INVALID_INPUT .and. out == -17, 'cash unequal lengths')
    code = physstats_cash([1, 2], [1.0_c_double, -1.0_c_double], out, detail)
    call expect(code /= PHYSSTATS_OK .and. out == -17, 'cash negative model')
  end subroutine check_rejections

end program fraction_cash
