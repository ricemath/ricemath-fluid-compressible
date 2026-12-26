% Made by r/tools/generate.py. Do not edit.
\name{volumetric_flow_at_reference}
\alias{volumetric_flow_at_reference}
\alias{volumetric_flow_at_reference_f32}
\title{volumetric flow at reference}
\description{Turns a mass flow of gas into the volume flow at a pressure and temperature that you choose.}
\usage{
volumetric_flow_at_reference(mass_flow, gas_constant, reference_pressure, reference_temperature)
volumetric_flow_at_reference_f32(mass_flow, gas_constant, reference_pressure, reference_temperature)
}
\arguments{
\item{mass_flow}{the mass flow in kg/s}
\item{gas_constant}{the gas constant in J/(kg K)}
\item{reference_pressure}{the reference pressure in pascal}
\item{reference_temperature}{the reference temperature in kelvin}
}
\value{A number.}
