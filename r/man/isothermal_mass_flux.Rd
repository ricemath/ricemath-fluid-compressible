% Made by r/tools/generate.py. Do not edit.
\name{isothermal_mass_flux}
\alias{isothermal_mass_flux}
\alias{isothermal_mass_flux_f32}
\title{isothermal mass flux}
\description{Tells you how much gas per area flows through a long pipe at constant temperature when you know the pressure at both ends.}
\usage{
isothermal_mass_flux(p1, p2, temperature, gas_constant, friction_factor, length, diameter)
isothermal_mass_flux_f32(p1, p2, temperature, gas_constant, friction_factor, length, diameter)
}
\arguments{
\item{p1}{the inlet pressure in pascal}
\item{p2}{the outlet pressure in pascal}
\item{temperature}{the static temperature in kelvin}
\item{gas_constant}{the gas constant in J/(kg K)}
\item{friction_factor}{the Darcy friction factor (no unit)}
\item{length}{the pipe length in metres}
\item{diameter}{the pipe inner diameter in metres}
}
\value{A named vector of numbers: mass_flux, outlet_pressure, choked.}
