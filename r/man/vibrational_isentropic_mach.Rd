% Made by r/tools/generate.py. Do not edit.
\name{vibrational_isentropic_mach}
\alias{vibrational_isentropic_mach}
\alias{vibrational_isentropic_mach_f32}
\title{vibrational isentropic mach}
\description{Tells you the speed of a hot gas from its temperature drop while allowing the molecules to store energy in vibration.}
\usage{
vibrational_isentropic_mach(gamma, theta_v, total_temperature, temperature)
vibrational_isentropic_mach_f32(gamma, theta_v, total_temperature, temperature)
}
\arguments{
\item{gamma}{the ratio of specific heats, finite and above 1}
\item{theta_v}{the vibrational temperature in kelvin}
\item{total_temperature}{the total temperature in kelvin}
\item{temperature}{the static temperature in kelvin}
}
\value{A number.}
