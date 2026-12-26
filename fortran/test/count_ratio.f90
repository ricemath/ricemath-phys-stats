! Replays the rows of tests/data/count_ratio.tsv through the count ratio and hardness ratio
! limits, with the tolerance of the Rust test. An absent upper limit is IEEE NaN with the
! status PHYSSTATS_ABSENT_LIMIT. Run from fortran/: the reference file is in ../tests/data.
program count_ratio
  use ricemath_physstats
  use, intrinsic :: ieee_arithmetic, only: ieee_is_nan
  implicit none
  integer :: failures, rows, absent_rows

  failures = 0
  rows = 0
  absent_rows = 0
  call replay('../tests/data/count_ratio.tsv')
  call check_absent_and_rejections()
  if (failures > 0) then
    print '(i0, a)', failures, ' failures'
    error stop 1
  end if
  print '(a, i0, a, i0)', 'count ratio tests passed, rows: ', rows, ', absent: ', absent_rows

contains

  subroutine expect(ok, what)
    logical, intent(in) :: ok
    character(len=*), intent(in) :: what
    if (ok) return
    failures = failures + 1
    if (failures <= 20) print '(2a)', 'FAIL: ', what
  end subroutine expect

  function close_to(got, want) result(ok)
    real(c_double), intent(in) :: got, want
    logical :: ok
    ok = abs(got - want) <= 1.0e-9_c_double + 1.0e-9_c_double * abs(want)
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

  function number_of(text) result(x)
    character(len=*), intent(in) :: text
    real(c_double) :: x
    read (text, *) x
  end function number_of

  function method_of(name) result(m)
    character(len=*), intent(in) :: name
    integer(c_int32_t) :: m
    select case (name)
    case ('exact')
      m = 0
    case ('wilson')
      m = 1
    case default
      m = 2
    end select
  end function method_of

  subroutine replay(path)
    character(len=*), intent(in) :: path
    character(len=2048) :: line
    character(len=:), allocatable :: kind, args, want, low_text, high_text
    real(c_double) :: pair(2), e(3), want_low, want_high, prior(2)
    integer(c_int32_t) :: code, a, b
    integer :: unit, status, sp
    type(physstats_detail) :: detail

    open (newunit=unit, file=path, status='old', action='read')
    do
      read (unit, '(a)', iostat=status) line
      if (status /= 0) exit
      if (line(1:1) == '#') cycle
      kind = piece(line, achar(9), 1)
      args = piece(line, achar(9), 2)
      want = piece(line, achar(9), 3)
      sp = index(want, ' ')
      low_text = want(1:sp - 1)
      high_text = trim(want(sp + 1:))
      want_low = number_of(low_text)
      a = nint(number_of(piece(args, '|', 1)))
      b = nint(number_of(piece(args, '|', 2)))
      e(1) = number_of(piece(args, '|', 3))
      e(2) = number_of(piece(args, '|', 4))
      e(3) = number_of(piece(args, '|', 5))
      prior = 1.0_c_double
      if (method_of(piece(args, '|', 6)) == 2) then
        prior(1) = number_of(piece(args, '|', 7))
        prior(2) = number_of(piece(args, '|', 8))
      end if
      pair = -17
      if (kind == 'ratio') then
        code = physstats_count_ratio_interval(a, b, e(1), e(2), e(3), method_of(piece(args, '|', 6)), &
                                              prior(1), prior(2), pair, detail)
      else
        code = physstats_hardness_ratio_interval(a, b, e(1), e(2), e(3), method_of(piece(args, '|', 6)), &
                                                 prior(1), prior(2), pair, detail)
      end if
      rows = rows + 1
      if (high_text == 'none') then
        absent_rows = absent_rows + 1
        call expect(code == PHYSSTATS_ABSENT_LIMIT .and. ieee_is_nan(pair(2)) .and. close_to(pair(1), want_low), &
                    kind // ' absent ' // args)
      else
        want_high = number_of(high_text)
        call expect(code == PHYSSTATS_OK .and. close_to(pair(1), want_low) .and. close_to(pair(2), want_high), &
                    kind // ' ' // args)
      end if
    end do
    close (unit)
    call expect(rows > 0, 'no row was replayed')
    call expect(absent_rows > 0, 'no absent row was replayed')
  end subroutine replay

  subroutine check_absent_and_rejections()
    type(physstats_detail) :: detail
    real(c_double) :: pair(2)
    integer(c_int32_t) :: code

    pair = -17
    code = physstats_count_ratio_interval(3, 0, 1.0_c_double, 1.0_c_double, 0.9_c_double, 0, &
                                          1.0_c_double, 1.0_c_double, pair, detail)
    call expect(code == PHYSSTATS_ABSENT_LIMIT .and. ieee_is_nan(pair(2)) .and. pair(1) > 0, 'b = 0 is absent')
    call expect(physstats_error_kind(code) == PHYSSTATS_ABSENT_LIMIT, 'kind of the absent status')
    pair = -17
    code = physstats_hardness_ratio_interval(3, 0, 1.0_c_double, 1.0_c_double, 0.9_c_double, 0, &
                                             1.0_c_double, 1.0_c_double, pair, detail)
    call expect(code == PHYSSTATS_OK .and. pair(2) == 1.0_c_double, 'hardness upper limit is 1')
    pair = -17
    code = physstats_count_ratio_interval(0, 0, 1.0_c_double, 1.0_c_double, 0.9_c_double, 0, &
                                          1.0_c_double, 1.0_c_double, pair, detail)
    call expect(physstats_error_kind(code) == PHYSSTATS_INVALID_INPUT .and. all(pair == -17), 'both counts 0')
    code = physstats_count_ratio_interval(-1, 2, 1.0_c_double, 1.0_c_double, 0.9_c_double, 0, &
                                          1.0_c_double, 1.0_c_double, pair, detail)
    call expect(code == PHYSSTATS_INVALID_INPUT + 256, 'negative count')
  end subroutine check_absent_and_rejections

end program count_ratio
