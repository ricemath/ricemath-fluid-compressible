% Made by r/tools/generate.py. Do not edit.
\name{adiabatic_mass_flux}
\alias{adiabatic_mass_flux}
\alias{adiabatic_mass_flux_f32}
\title{adiabatic mass flux}
\description{Tells you how much gas per area flows through a long insulated pipe when you know the pressure at both ends and the gas state at the start. It also gives the Mach numbers at both ends. Only the subsonic branch is solved.}
\usage{
adiabatic_mass_flux(gamma, p1, t1, p2, gas_constant, loss)
adiabatic_mass_flux_f32(gamma, p1, t1, p2, gas_constant, loss)
}
\arguments{
\item{gamma}{the ratio of specific heats, finite and above 1}
\item{p1}{the inlet pressure in pascal}
\item{t1}{the inlet temperature in kelvin}
\item{p2}{the outlet pressure in pascal}
\item{gas_constant}{the gas constant in J/(kg K)}
\item{loss}{the friction loss f L / D (no unit), finite and above 0}
}
\value{A named vector of numbers: mass_flux, mach_1, mach_2, temperature_2, outlet_pressure, choked.}
