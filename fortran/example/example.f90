program example
  use ricemath_physstats
  implicit none
  real(c_double) :: z
  integer(c_int32_t) :: code
  type(physstats_detail) :: detail

  ! 10 expected signal events on 100 expected background events.
  code = physstats_asimov_discovery_z(10.0_c_double, 100.0_c_double, z, detail)
  if (code /= PHYSSTATS_OK) error stop 'asimov_discovery_z failed'
  print '(a, f8.6)', 'z = ', z

  ! A negative background is rejected: a status comes back and the program goes on.
  code = physstats_asimov_discovery_z(10.0_c_double, -1.0_c_double, z, detail)
  print '(a)', physstats_error_kind_name(code) // ' ' // physstats_text(detail%field) &
    // ': ' // physstats_text(detail%reason)
end program example
