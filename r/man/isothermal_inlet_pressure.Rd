% Made by r/tools/generate.py. Do not edit.
\name{isothermal_inlet_pressure}
\alias{isothermal_inlet_pressure}
\alias{isothermal_inlet_pressure_f32}
\title{isothermal inlet pressure}
\description{Tells you the pressure at the start of a long pipe at constant temperature when you know the outlet pressure and the mass flux.}
\usage{
isothermal_inlet_pressure(p2, mass_flux, temperature, gas_constant, friction_factor, length, diameter)
isothermal_inlet_pressure_f32(p2, mass_flux, temperature, gas_constant, friction_factor, length, diameter)
}
\arguments{
\item{p2}{the outlet pressure in pascal}
\item{mass_flux}{the mass flux in kg/(m^2 s)}
\item{temperature}{the static temperature in kelvin}
\item{gas_constant}{the gas constant in J/(kg K)}
\item{friction_factor}{the Darcy friction factor (no unit)}
\item{length}{the pipe length in metres}
\item{diameter}{the pipe inner diameter in metres}
}
\value{A number.}
