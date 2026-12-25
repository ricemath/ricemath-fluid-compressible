% Made by r/tools/generate.py. Do not edit.
\name{isothermal_outlet_pressure}
\alias{isothermal_outlet_pressure}
\alias{isothermal_outlet_pressure_f32}
\title{isothermal outlet pressure}
\description{Tells you the pressure at the end of a long pipe at constant temperature when you know the inlet pressure and the mass flux.}
\usage{
isothermal_outlet_pressure(p1, mass_flux, temperature, gas_constant, friction_factor, length, diameter)
isothermal_outlet_pressure_f32(p1, mass_flux, temperature, gas_constant, friction_factor, length, diameter)
}
\arguments{
\item{p1}{the inlet pressure in pascal}
\item{mass_flux}{the mass flux in kg/(m^2 s)}
\item{temperature}{the static temperature in kelvin}
\item{gas_constant}{the gas constant in J/(kg K)}
\item{friction_factor}{the Darcy friction factor (no unit)}
\item{length}{the pipe length in metres}
\item{diameter}{the pipe inner diameter in metres}
}
\value{A number.}
